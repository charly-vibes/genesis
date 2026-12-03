//! Integration tests for the one comparison path
//! (openspec change add-version-source-abstraction).

#![cfg(feature = "update-check")]

use genesis::update_check::is_outdated;

#[test]
fn installed_lower_reports_outdated() {
    assert!(is_outdated("1.0.0", "2.0.0"));
    assert!(is_outdated("2026.9.28", "2026.10.4"), "calendar fallback");
}

#[test]
fn installed_equal_reports_current() {
    assert!(!is_outdated("2.0.0", "2.0.0"));
}

#[test]
fn prerelease_installed_reports_current() {
    assert!(
        !is_outdated("2.0.0-rc.1", "2.0.0"),
        "an installed pre-release of the published version is current"
    );
}
