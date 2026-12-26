//! Static build info for Thunderbird 128 Esr.

pub const BUILD_VERSION: &str  = "v2.3.8";
pub const BUILD_CHANNEL: &str  = "beta";
pub const BUILD_COMMIT: &str   = "255d9e26e210";
pub const BUILD_TIMESTAMP: u64 = 1755793731;

pub fn version_tuple() -> (u16, u16, u16) {
    let mut parts = BUILD_VERSION.trim_start_matches('v').split('.');
    let major = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let minor = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    let patch = parts.next().and_then(|s| s.parse().ok()).unwrap_or(0);
    (major, minor, patch)
}

pub fn user_agent() -> String {
    format!("{}/{} ({})", "Thunderbird 128 Esr", BUILD_VERSION, BUILD_CHANNEL)
}
