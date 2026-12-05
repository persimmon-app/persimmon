// SPDX-License-Identifier: GPL-3.0-or-later
//! The bundle carries Persimmon's logo (DD-64), not the skeleton's
//! placeholder: each icon file differs from the one the skeleton shipped.

macro_rules! icon_pair {
    ($name:literal) => {
        (
            $name,
            &include_bytes!(concat!("../icons/", $name))[..],
            &include_bytes!(concat!("fixtures/placeholder-icons/", $name))[..],
        )
    };
}

#[test]
fn no_app_icon_is_the_placeholder() {
    let pairs = [
        icon_pair!("32x32.png"),
        icon_pair!("128x128.png"),
        icon_pair!("128x128@2x.png"),
        icon_pair!("icon.png"),
        icon_pair!("icon.icns"),
    ];
    for (name, icon, placeholder) in pairs {
        assert_ne!(icon, placeholder, "{name} is still the placeholder");
    }
}
