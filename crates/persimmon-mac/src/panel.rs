// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! Windows as non-activating floating panels (spec D4, D5): on every
//! Space, over full-screen apps, and never taking focus from the app you
//! drag out of. The drop window and the wheel each become one, kept by
//! name. The window's contents move into a native `NSPanel`; the window's
//! own class is never changed, since Tauri's window class carries state of
//! its own.

use std::cell::RefCell;
use std::collections::HashMap;
use std::ptr::NonNull;

use block2::RcBlock;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, ProtocolObject};
use objc2::{MainThreadMarker, MainThreadOnly, Message, define_class, msg_send};
use objc2_app_kit::{
    NSAutoresizingMaskOptions, NSBackingStoreType, NSEvent, NSFloatingWindowLevel, NSPanel,
    NSResponder, NSScreen, NSStatusWindowLevel, NSView, NSWindow, NSWindowCollectionBehavior,
    NSWindowDidMoveNotification, NSWindowOrderingMode, NSWindowStyleMask,
};
use objc2_foundation::{
    NSNotification, NSNotificationCenter, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize,
};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

thread_local! {
    /// The panels made so far, by name: only ever touched on the main
    /// thread.
    static PANELS: RefCell<HashMap<String, Retained<NSPanel>>> = RefCell::new(HashMap::new());
    /// The panels' move observers, kept for the app's life as the panels
    /// are.
    static OBSERVERS: RefCell<Vec<Retained<ProtocolObject<dyn NSObjectProtocol>>>> =
        const { RefCell::new(Vec::new()) };
}

/// How high a panel floats.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelLevel {
    /// Over other apps' windows, below alerts and the menu bar: the drop
    /// window, which stays put for a long time.
    Floating,
    /// Over nearly everything, for the moment it shows: the wheel.
    Status,
}

define_class!(
    // SAFETY: NSPanel has no subclassing requirements beyond NSWindow's;
    // this class adds no instance variables and overrides one getter.
    #[unsafe(super(NSPanel, NSWindow, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PersimmonKeyablePanel"]
    struct KeyablePanel;

    impl KeyablePanel {
        /// A borderless window can't take the keyboard unless it says so:
        /// the wheel needs it for Esc when it waits for a click.
        #[unsafe(method(canBecomeKeyWindow))]
        fn can_become_key_window(&self) -> bool {
            true
        }
    }
);

define_class!(
    // SAFETY: NSView has no subclassing requirements this class breaks; it
    // adds no instance variables.
    #[unsafe(super(NSView, NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "PersimmonGrip"]
    struct Grip;

    impl Grip {
        /// Takes the clicks inside it, over the webview below.
        #[unsafe(method(hitTest:))]
        fn hit_test(&self, point: NSPoint) -> *mut NSView {
            if contains(self.frame(), point) {
                let view: &NSView = self;
                view as *const NSView as *mut NSView
            } else {
                std::ptr::null_mut()
            }
        }

        /// A click on a panel that isn't key still moves it.
        #[unsafe(method(acceptsFirstMouse:))]
        fn accepts_first_mouse(&self, _event: Option<&NSEvent>) -> bool {
            true
        }

        /// The window server moves the panel from here on.
        #[unsafe(method(mouseDown:))]
        fn mouse_down(&self, event: &NSEvent) {
            if let Some(window) = self.window() {
                window.performWindowDragWithEvent(event);
            }
        }
    }
);

/// Every Space, over full-screen apps, and not moved by Exposé.
pub fn panel_behaviour() -> NSWindowCollectionBehavior {
    NSWindowCollectionBehavior::CanJoinAllSpaces
        | NSWindowCollectionBehavior::FullScreenAuxiliary
        | NSWindowCollectionBehavior::Stationary
}

/// Move `window`'s contents (its webview) into a new non-activating
/// floating panel of the same size and place, and keep the window hidden
/// from then on: the panel floats over full-screen apps on every Space,
/// and clicking or dropping on it never takes focus from the app in front.
/// Show and hide it with [`set_panel_visible`], by `name`. `takes_keys`
/// lets it take the keyboard when asked ([`focus_panel`]), still without
/// activating the app. Add anything that belongs over the webview (the
/// promise overlay) before this. Main thread only.
pub fn adopt_as_panel(
    window: &impl HasWindowHandle,
    name: &str,
    takes_keys: bool,
    level: PanelLevel,
) -> Result<(), String> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err("not on the main thread".into());
    };
    let handle = window.window_handle().map_err(|e| e.to_string())?;
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return Err("not an AppKit window".into());
    };
    #[allow(unsafe_code)]
    // SAFETY: `window_handle` borrows the window for this call, so its
    // `ns_view` points at a live NSView; we're on the main thread, where
    // AppKit objects may be used.
    let view: &NSView = unsafe { handle.ns_view.cast::<NSView>().as_ref() };
    let Some(window) = view.window() else {
        return Err("the view has no window".into());
    };
    let Some(content) = window.contentView() else {
        return Err("the window has no content view".into());
    };
    let frame = window.frame();
    let style = NSWindowStyleMask::Borderless | NSWindowStyleMask::NonactivatingPanel;
    let panel: Retained<NSPanel> = if takes_keys {
        let this = KeyablePanel::alloc(mtm).set_ivars(());
        #[allow(unsafe_code)]
        // SAFETY: initWithContentRect:styleMask:backing:defer: is NSWindow's
        // designated initialiser, with these argument types; the subclass
        // has no instance variables of its own to set first.
        let keyable: Retained<KeyablePanel> = unsafe {
            msg_send![super(this), initWithContentRect: frame, styleMask: style, backing: NSBackingStoreType::Buffered, defer: false]
        };
        Retained::into_super(keyable)
    } else {
        NSPanel::initWithContentRect_styleMask_backing_defer(
            NSPanel::alloc(mtm),
            frame,
            style,
            NSBackingStoreType::Buffered,
            false,
        )
    };
    #[allow(unsafe_code)]
    // SAFETY: the panel is kept in PANELS for the app's life, so closing it
    // must not release it as well.
    unsafe {
        panel.setReleasedWhenClosed(false);
    }
    // Moving the content view moves the webview with everything attached
    // to it (its drop handling, its scripts, any overlay already on it).
    // The window gets an empty view in its place: Tauri expects every
    // window to have one.
    // Detached first: had the panel taken it while the window still held
    // it, the window's swap would pull it back out of the panel.
    window.setContentView(Some(&NSView::new(mtm)));
    panel.setContentView(Some(&content));
    let moved = panel.contentView().is_some_and(|v| v == content)
        && content.window().is_some_and(|w| *w == **panel);
    if !moved {
        return Err("the window's contents didn't move into the panel".into());
    }
    panel.setFrame_display(frame, false);
    panel.setBackgroundColor(Some(&window.backgroundColor()));
    panel.setOpaque(false);
    panel.setHasShadow(true);
    panel.setFloatingPanel(true);
    panel.setHidesOnDeactivate(false);
    panel.setBecomesKeyOnlyIfNeeded(true);
    panel.setLevel(match level {
        PanelLevel::Floating => NSFloatingWindowLevel,
        PanelLevel::Status => NSStatusWindowLevel,
    });
    panel.setCollectionBehavior(panel_behaviour());
    window.orderOut(None);
    PANELS.with(|p| p.borrow_mut().insert(name.to_string(), panel));
    Ok(())
}

/// Run `f` on the panel called `name`, if there is one. Main thread only.
fn with_panel<R>(name: &str, f: impl FnOnce(&NSPanel) -> R) -> Result<Option<R>, String> {
    if MainThreadMarker::new().is_none() {
        return Err("not on the main thread".into());
    }
    Ok(PANELS.with(|p| p.borrow().get(name).map(|panel| f(panel))))
}

/// Show or hide the panel called `name`; `Ok(false)` when there's none (so
/// the window itself is shown instead). Main thread only.
pub fn set_panel_visible(name: &str, show: bool) -> Result<bool, String> {
    with_panel(name, |panel| {
        if show {
            panel.orderFrontRegardless();
        } else {
            panel.orderOut(None);
        }
    })
    .map(|done| done.is_some())
}

/// Where the panel called `name` is: `(x, y, width, height)` in AppKit's
/// screen points, its origin at the bottom left; `None` when there's no
/// such panel. Main thread only.
pub fn panel_frame(name: &str) -> Result<Option<(f64, f64, f64, f64)>, String> {
    with_panel(name, |panel| {
        let f = panel.frame();
        (f.origin.x, f.origin.y, f.size.width, f.size.height)
    })
}

/// Whether the panel called `name` can take the keyboard; `Ok(false)`
/// when there's none. Main thread only.
pub fn takes_keys(name: &str) -> Result<bool, String> {
    with_panel(name, |panel| panel.canBecomeKeyWindow()).map(|k| k.unwrap_or(false))
}

/// Give the panel called `name` the keyboard (for Esc), without
/// activating the app; `Ok(false)` when there's none. Main thread only.
pub fn focus_panel(name: &str) -> Result<bool, String> {
    with_panel(name, |panel| panel.makeKeyAndOrderFront(None)).map(|done| done.is_some())
}

/// Centre the panel called `name` on `centre`, a point in AppKit's screen
/// coordinates (origin at the bottom left of the main screen), kept whole
/// on the screen that point is on. The centre it landed on, which an edge
/// may have moved; `Ok(None)` when there's no such panel. Main thread only.
pub fn place_panel(name: &str, centre: (f64, f64)) -> Result<Option<(f64, f64)>, String> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err("not on the main thread".into());
    };
    let point = NSPoint::new(centre.0, centre.1);
    let screens = NSScreen::screens(mtm);
    let screen = screens
        .iter()
        .map(|s| s.frame())
        .find(|f| contains(*f, point))
        .or_else(|| screens.iter().next().map(|s| s.frame()));
    with_panel(name, |panel| {
        let size = panel.frame().size;
        let origin = match screen {
            Some(frame) => placed(size, centre, frame),
            None => NSPoint::new(centre.0 - size.width / 2.0, centre.1 - size.height / 2.0),
        };
        panel.setFrameOrigin(origin);
        centre_of(origin, size)
    })
}

/// The centre of a `size` window at `origin`.
fn centre_of(origin: NSPoint, size: NSSize) -> (f64, f64) {
    (origin.x + size.width / 2.0, origin.y + size.height / 2.0)
}

/// Give the panel called `name` a grip across its top `height` points that
/// moves it, over its webview; `Ok(false)` when there's no such panel.
/// Main thread only.
pub fn add_grip(name: &str, height: f64) -> Result<bool, String> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err("not on the main thread".into());
    };
    with_panel(name, |panel| {
        let Some(content) = panel.contentView() else {
            return false;
        };
        let bounds = content.bounds();
        let flipped = content.isFlipped();
        let y = if flipped {
            0.0
        } else {
            bounds.size.height - height
        };
        let frame = NSRect::new(NSPoint::new(0.0, y), NSSize::new(bounds.size.width, height));
        let grip = Grip::alloc(mtm).set_ivars(());
        #[allow(unsafe_code)]
        // SAFETY: `initWithFrame:` is NSView's designated initialiser, called
        // once on a freshly allocated object with no ivars of its own.
        let grip: Retained<Grip> = unsafe { msg_send![super(grip), initWithFrame: frame] };
        // Kept at the top as the panel's width changes.
        let top = if flipped {
            NSAutoresizingMaskOptions::ViewMaxYMargin
        } else {
            NSAutoresizingMaskOptions::ViewMinYMargin
        };
        grip.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable | top);
        content.addSubview_positioned_relativeTo(&grip, NSWindowOrderingMode::Above, None);
        true
    })
    .map(|added| added.unwrap_or(false))
}

/// Call `f` with the panel called `name`'s new origin (AppKit's screen
/// points) each time it moves; `Ok(false)` when there's no such panel.
/// Main thread only, and `f` is called on it.
pub fn on_moved(name: &str, f: impl Fn((f64, f64)) + 'static) -> Result<bool, String> {
    let Some(panel) = with_panel(name, |panel| panel.retain())? else {
        return Ok(false);
    };
    let watched = panel.clone();
    let block = RcBlock::new(move |_: NonNull<NSNotification>| {
        let origin = watched.frame().origin;
        f((origin.x, origin.y));
    });
    let object: &AnyObject = &panel;
    #[allow(unsafe_code)]
    // SAFETY: NSWindowDidMoveNotification is AppKit's constant for the
    // process's life, and its object is a window, as `panel` is. With no
    // queue the block runs where AppKit posts the notification, the main
    // thread, where the panel's frame may be read.
    let token = unsafe {
        NSNotificationCenter::defaultCenter().addObserverForName_object_queue_usingBlock(
            Some(NSWindowDidMoveNotification),
            Some(object),
            None,
            &block,
        )
    };
    OBSERVERS.with(|o| o.borrow_mut().push(token));
    Ok(true)
}

/// Move the panel called `name` to `origin` (AppKit's screen points),
/// only if it's then whole on one screen: a place on a display that's
/// gone is forgotten, and `Ok(false)` says so (as for no such panel).
/// Main thread only.
pub fn move_panel(name: &str, origin: (f64, f64)) -> Result<bool, String> {
    let Some(mtm) = MainThreadMarker::new() else {
        return Err("not on the main thread".into());
    };
    let screens: Vec<NSRect> = NSScreen::screens(mtm).iter().map(|s| s.frame()).collect();
    with_panel(name, |panel| {
        let origin = NSPoint::new(origin.0, origin.1);
        let fits = on_screen(origin, panel.frame().size, &screens);
        if fits {
            panel.setFrameOrigin(origin);
        }
        fits
    })
    .map(|moved| moved.unwrap_or(false))
}

/// Whether a `size` window at `origin` is whole inside one of `screens`.
fn on_screen(origin: NSPoint, size: NSSize, screens: &[NSRect]) -> bool {
    screens.iter().any(|s| {
        origin.x >= s.origin.x
            && origin.y >= s.origin.y
            && origin.x + size.width <= s.origin.x + s.size.width
            && origin.y + size.height <= s.origin.y + s.size.height
    })
}

/// Whether `rect` holds `p`, its left and bottom edges included.
fn contains(rect: NSRect, p: NSPoint) -> bool {
    p.x >= rect.origin.x
        && p.x < rect.origin.x + rect.size.width
        && p.y >= rect.origin.y
        && p.y < rect.origin.y + rect.size.height
}

/// The origin that centres a `size` window on `centre`, moved the least
/// needed to keep it whole inside `screen`.
fn placed(size: NSSize, centre: (f64, f64), screen: NSRect) -> NSPoint {
    let clamp = |v: f64, lo: f64, span: f64, len: f64| v.max(lo).min(lo + span - len);
    NSPoint::new(
        clamp(
            centre.0 - size.width / 2.0,
            screen.origin.x,
            screen.size.width,
            size.width,
        ),
        clamp(
            centre.1 - size.height / 2.0,
            screen.origin.y,
            screen.size.height,
            size.height,
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use raw_window_handle::{HandleError, HasWindowHandle, WindowHandle};

    /// A window handle that must never be asked for: the main-thread check
    /// comes first.
    struct Untouched;
    impl HasWindowHandle for Untouched {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            panic!("the handle was read off the main thread")
        }
    }

    #[test]
    fn the_panel_floats_on_every_space_and_over_full_screen() {
        let b = panel_behaviour();
        assert!(b.contains(NSWindowCollectionBehavior::CanJoinAllSpaces));
        assert!(b.contains(NSWindowCollectionBehavior::FullScreenAuxiliary));
    }

    #[test]
    fn off_the_main_thread_it_refuses() {
        let refused = Err("not on the main thread".to_string());
        assert_eq!(
            adopt_as_panel(&Untouched, "drop", false, PanelLevel::Floating),
            Err("not on the main thread".to_string())
        );
        assert_eq!(set_panel_visible("drop", true), refused);
        assert_eq!(
            place_panel("drop", (100.0, 100.0)),
            Err("not on the main thread".to_string())
        );
        assert_eq!(focus_panel("wheel"), refused);
        assert_eq!(
            panel_frame("wheel"),
            Err("not on the main thread".to_string())
        );
    }

    #[test]
    fn panels_are_kept_by_name() {
        let refused = Err("not on the main thread".to_string());
        for name in ["drop", "wheel", "unknown"] {
            assert_eq!(set_panel_visible(name, false), refused, "{name}");
            assert_eq!(
                place_panel(name, (0.0, 0.0)),
                Err("not on the main thread".to_string()),
                "{name}"
            );
        }
        // No panel by that name: nothing to show, and the caller shows the
        // window itself.
        assert!(!PANELS.with(|p| p.borrow().contains_key("unknown")));
    }

    #[test]
    fn a_remembered_place_off_every_screen_is_forgotten() {
        let main = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 900.0));
        let size = NSSize::new(160.0, 120.0);
        assert!(on_screen(NSPoint::new(100.0, 100.0), size, &[main]));
        assert!(!on_screen(NSPoint::new(2000.0, 100.0), size, &[main]));
        assert!(
            !on_screen(NSPoint::new(1400.0, 100.0), size, &[main]),
            "half off"
        );
        // A second display to the left, at negative x.
        let left = NSRect::new(NSPoint::new(-1920.0, 0.0), NSSize::new(1920.0, 1080.0));
        assert!(on_screen(NSPoint::new(-500.0, 900.0), size, &[main, left]));
        assert!(
            !on_screen(NSPoint::new(-500.0, 900.0), size, &[main]),
            "unplugged"
        );
        assert!(
            !on_screen(NSPoint::new(-80.0, 100.0), size, &[main, left]),
            "across both"
        );
        assert!(!on_screen(NSPoint::new(100.0, 100.0), size, &[]));
    }

    #[test]
    fn a_clamped_panel_reports_where_it_landed() {
        let screen = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 900.0));
        let size = NSSize::new(320.0, 360.0);
        assert_eq!(
            centre_of(placed(size, (10.0, 10.0), screen), size),
            (160.0, 180.0)
        );
        assert_eq!(
            centre_of(placed(size, (720.0, 450.0), screen), size),
            (720.0, 450.0)
        );
    }

    #[test]
    fn a_panel_is_centred_on_the_point_and_kept_on_its_screen() {
        let screen = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(1440.0, 900.0));
        let size = NSSize::new(320.0, 360.0);
        let at = |x, y| placed(size, (x, y), screen);
        assert_eq!(at(720.0, 450.0), NSPoint::new(560.0, 270.0));
        // Pushed back inside near every edge.
        assert_eq!(at(10.0, 10.0), NSPoint::new(0.0, 0.0));
        assert_eq!(at(1435.0, 895.0), NSPoint::new(1120.0, 540.0));
        // A second display to the left, at negative x.
        let left = NSRect::new(NSPoint::new(-1920.0, 0.0), NSSize::new(1920.0, 1080.0));
        assert_eq!(
            placed(size, (-1900.0, 500.0), left),
            NSPoint::new(-1920.0, 320.0)
        );
    }
}
