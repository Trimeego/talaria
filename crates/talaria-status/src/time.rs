//! RFC 3339 UTC timestamps without a date library.

use std::time::{SystemTime, UNIX_EPOCH};

pub fn now_rfc3339() -> String {
    format_unix(
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| (d.as_secs() as i64, d.subsec_millis()))
            .unwrap_or((0, 0)),
    )
}

/// `(seconds, milliseconds)` since the epoch as `YYYY-MM-DDTHH:MM:SS.mmmZ`.
pub fn format_unix((secs, ms): (i64, u32)) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    // Civil date from days since 1970-01-01 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{ms:03}Z",
        rem / 3600,
        rem % 3600 / 60,
        rem % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_known_instants() {
        assert_eq!(format_unix((0, 0)), "1970-01-01T00:00:00.000Z");
        assert_eq!(format_unix((1_796_187_309, 42)), "2026-12-02T04:55:09.042Z");
        assert_eq!(format_unix((951_782_400, 0)), "2000-02-29T00:00:00.000Z");
        assert_eq!(format_unix((-1, 999)), "1969-12-31T23:59:59.999Z");
    }
}
