//! The seconds since 1970: the system's clock at the terminal, the
//! browser's in a page.

/// Whole seconds since 1970-01-01 00:00:00 GMT; 0 for a clock set
/// before then.
#[cfg(not(target_arch = "wasm32"))]
#[must_use]
pub fn secs() -> u64 {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
    now.map_or(0, |d| d.as_secs())
}

/// Whole seconds since 1970-01-01 00:00:00 GMT, from the browser's
/// clock: its milliseconds, written as a whole number and read back,
/// which needs no lossy cast.
#[cfg(target_arch = "wasm32")]
#[must_use]
pub fn secs() -> u64 {
    let ms = js_sys::Date::now();
    format!("{:.0}", (ms / 1000.0).floor()).parse().unwrap_or(0)
}
