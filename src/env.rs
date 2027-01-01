use super::*;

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
