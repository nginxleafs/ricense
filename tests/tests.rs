use ricense::licenses::LICENSES;
use ricense::licenses::get_license;

#[test]
fn test_all_licenses_can_be_read() {
    LICENSES
        .into_iter()
        .for_each(|license| assert!(get_license(license).is_some()));
}

#[test]
fn check_unknown_license() {
    let license = "Unknown license";
    assert!(get_license(license).is_none());
}
