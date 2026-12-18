use super::*;

use std::ffi::{CStr, CString};

/// Gets the version of the application through the `CARGO_PKG_VERSION_*` environment
/// variables.
pub fn application_version() -> Version {
    use crate::sync::LazyLock;
    static MAJOR: &str = env!("CARGO_PKG_VERSION_MAJOR");
    static MINOR: &str = env!("CARGO_PKG_VERSION_MINOR");
    static PATCH: &str = env!("CARGO_PKG_VERSION_PATCH");
    static VERSION: LazyLock<Version> = LazyLock::new(|| {
        let major = str::parse(MAJOR).unwrap();
        let minor = str::parse(MINOR).unwrap();
        let patch = str::parse(PATCH).unwrap();
        Version::new(0, major, minor, patch)
    });
    *VERSION
}

/// Gets the name of the application through the `CARGO_PKG_NAME` environment
/// variable.
///
/// Returns the name as both `str` and `CStr` as a `(&str, &CStr)` tuple.
pub fn application_name() -> (&'static str, &'static CStr) {
    use crate::sync::LazyLock;
    static NAME: &str = env!("CARGO_PKG_NAME");
    static CNAME: LazyLock<CString> = LazyLock::new(|| {
        let mut bytes: Vec<u8> = NAME.as_bytes().to_vec();
        bytes.push(0);
        let cvalue = CString
            ::from_vec_with_nul(bytes)
            .unwrap();
        cvalue
    });
    (&NAME, &*CNAME)
}

/// Returns the version of `leimu`.
pub fn engine_version() -> Version {
    Version::new(0, 0, 1, 0)
}

/// Returns the name "leimu".
///
/// Returns the name as both `str` and `CStr` as a `(&str, &CStr)` tuple.
pub fn engine_name() -> (&'static str, &'static CStr) {
    ("leimu", c"leimu")
}
