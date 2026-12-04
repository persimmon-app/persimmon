// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2026 Persimmon contributors

//! Panels on the main thread, where AppKit needs them: this test runs
//! without the test harness, so `main` is the process's main thread.

#[cfg(target_os = "macos")]
fn main() {
    use objc2::MainThreadOnly;
    use objc2_app_kit::{NSApplication, NSBackingStoreType, NSView, NSWindow, NSWindowStyleMask};
    use objc2_foundation::{NSPoint, NSRect, NSSize};
    use raw_window_handle::{
        AppKitWindowHandle, HandleError, HasWindowHandle, RawWindowHandle, WindowHandle,
    };

    struct Handle(std::ptr::NonNull<std::ffi::c_void>);
    impl HasWindowHandle for Handle {
        fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
            let raw = RawWindowHandle::AppKit(AppKitWindowHandle::new(self.0));
            // SAFETY: the view outlives the handle; the test keeps it.
            #[allow(unsafe_code)]
            Ok(unsafe { WindowHandle::borrow_raw(raw) })
        }
    }

    let mtm = objc2::MainThreadMarker::new().expect("main thread");
    let _app = NSApplication::sharedApplication(mtm);
    let window = |mtm| {
        let rect = NSRect::new(NSPoint::new(0.0, 0.0), NSSize::new(320.0, 360.0));
        #[allow(unsafe_code)]
        // SAFETY: a plain borderless window on the main thread, with the
        // designated initialiser's argument types.
        let w = unsafe {
            NSWindow::initWithContentRect_styleMask_backing_defer(
                NSWindow::alloc(mtm),
                rect,
                NSWindowStyleMask::Borderless,
                NSBackingStoreType::Buffered,
                false,
            )
        };
        #[allow(unsafe_code)]
        // SAFETY: the window stays alive in this test's frame.
        unsafe {
            w.setReleasedWhenClosed(false)
        };
        let view = NSView::new(mtm);
        w.setContentView(Some(&view));
        let ptr = std::ptr::NonNull::from(&*view).cast();
        (w, view, Handle(ptr))
    };

    let (_w1, _v1, wheel) = window(mtm);
    use persimmon_mac::panel::{self, PanelLevel};
    panel::adopt_as_panel(&wheel, "wheel", true, PanelLevel::Status).unwrap();
    assert_eq!(
        persimmon_mac::panel::takes_keys("wheel"),
        Ok(true),
        "the wheel must take the keyboard for Esc"
    );
    let (_w2, _v2, drop) = window(mtm);
    panel::adopt_as_panel(&drop, "drop", false, PanelLevel::Floating).unwrap();
    assert_eq!(panel::takes_keys("drop"), Ok(false));
    assert_eq!(panel::takes_keys("nothing"), Ok(false));

    // The drop panel's grip, its move observer, and a place on no screen.
    assert_eq!(panel::add_grip("drop", 14.0), Ok(true));
    assert_eq!(panel::add_grip("nothing", 14.0), Ok(false));
    let heard = std::rc::Rc::new(std::cell::Cell::new(None));
    let tell = heard.clone();
    assert_eq!(
        panel::on_moved("drop", move |o| tell.set(Some(o))),
        Ok(true)
    );
    assert_eq!(panel::on_moved("nothing", |_| {}), Ok(false));
    let landed = panel::place_panel("drop", (400.0, 300.0)).unwrap();
    assert!(landed.is_some());
    assert!(heard.get().is_some(), "a move of the panel is heard");
    let before = panel::panel_frame("drop").unwrap();
    assert_eq!(panel::move_panel("drop", (1.0e6, 1.0e6)), Ok(false));
    assert_eq!(
        panel::panel_frame("drop").unwrap(),
        before,
        "left where it was"
    );
    println!("keyable_panel: ok");
}

#[cfg(not(target_os = "macos"))]
fn main() {}
