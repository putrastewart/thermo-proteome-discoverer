//! Static build info for Thermo Proteome Discoverer.

pub const BUILD_VERSION: &str  = "v2.4.12";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "c5fe2af528e2";
pub const BUILD_TIMESTAMP: u64 = 1737339168;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Thermo Proteome Discoverer", BUILD_VERSION, BUILD_CHANNEL)
}
