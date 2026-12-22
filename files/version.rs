//! Static build info for Arturia Comp Diode 609.

pub const BUILD_VERSION: &str  = "v3.7.13";
pub const BUILD_CHANNEL: &str  = "stable";
pub const BUILD_COMMIT: &str   = "9aa72b884346";
pub const BUILD_TIMESTAMP: u64 = 1778555056;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Arturia Comp Diode 609", BUILD_VERSION, BUILD_CHANNEL)
}
