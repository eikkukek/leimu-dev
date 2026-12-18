use super::*;

use std::ffi::{CStr, CString};

pub(crate) fn engine_version() -> Version {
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

pub(crate) fn engine_name() -> (&'static str, &'static CStr) {
    use crate::sync::LazyLock;
    static NAME: &str = env!("CARGO_PKG_NAME");
    static CNAME: LazyLock<CString> = LazyLock::new(|| {
        let mut bytes: Vec<u8> = NAME.as_bytes().to_vec();
        bytes.push(0);
        CString::new(NAME).unwrap()
    });
    (NAME, &*CNAME)
}
