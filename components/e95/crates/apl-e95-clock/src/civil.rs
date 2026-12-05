//! Seconds since 1970 as a civil date and time.

/// The stamp for now; empty where there is no clock to read (the
/// browser's WebAssembly, whose page has its own).
#[must_use]
pub fn stamp() -> String {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH);
        now.map_or_else(|_| String::new(), |d| stamp_at(d.as_secs()))
    }
    #[cfg(target_arch = "wasm32")]
    String::new()
}

/// The stamp for `secs` seconds after 1970-01-01 00:00:00 GMT.
#[must_use]
pub fn stamp_at(secs: u64) -> String {
    let (days, rest) = (secs / 86_400, secs % 86_400);
    let (year, month, day) = civil(i64::try_from(days).unwrap_or(0));
    let (hour, minute, second) = (rest / 3600, rest / 60 % 60, rest % 60);
    format!("{year}-{month:02}-{day:02} {hour}.{minute:02}.{second:02} (GMT)")
}

/// The year, month and day `days` after 1970-01-01, in the proleptic
/// Gregorian calendar (the days-from-civil method, inverted).
fn civil(days: i64) -> (i64, i64, i64) {
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let march_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * march_month + 2) / 5 + 1;
    let month = if march_month < 10 {
        march_month + 3
    } else {
        march_month - 9
    };
    (year_of_era + era * 400 + i64::from(month <= 2), month, day)
}

#[cfg(test)]
mod tests {
    use super::stamp_at;

    #[test]
    fn known_moments() {
        assert_eq!(stamp_at(0), "1970-01-01 0.00.00 (GMT)");
        assert_eq!(stamp_at(733_224_430), "1993-03-27 9.27.10 (GMT)");
        assert_eq!(stamp_at(951_782_400), "2000-02-29 0.00.00 (GMT)");
    }
}
