//! Shared human-readable formatting helpers.
//!
//! Canonical implementations of file-size and relative-time strings used
//! across the CLI and frontend. Do not hand-roll copies of these; call them.

use chrono::{DateTime, Utc};

/// Format a byte count as a human-readable string (binary units, 1024-based).
///
/// Output style: integer bytes below 1 KiB (`"500 B"`), one decimal above
/// (`"1.5 KB"`, `"1.0 GB"`), units B/KB/MB/GB/TB. Non-positive sizes
/// render as `"0 B"`.
pub fn format_size(bytes: i64) -> String {
    if bytes <= 0 {
        return "0 B".to_string();
    }
    const UNITS: &[&str] = &["B", "KB", "MB", "GB", "TB"];
    let mut size = bytes as f64;
    let mut unit_idx = 0;
    while size >= 1024.0 && unit_idx < UNITS.len() - 1 {
        size /= 1024.0;
        unit_idx += 1;
    }
    if unit_idx == 0 {
        format!("{} B", bytes)
    } else {
        format!("{:.1} {}", size, UNITS[unit_idx])
    }
}

/// Format an RFC 3339 timestamp as a human-readable relative time.
///
/// Falls back to the date portion of the input when parsing fails.
pub fn format_relative_time(ts: &str) -> String {
    let dt = DateTime::parse_from_rfc3339(ts);
    let Ok(past) = dt else {
        return ts.split('T').next().unwrap_or("Unknown").to_string();
    };
    format_relative_time_dt(&past.with_timezone(&Utc))
}

/// Format a `DateTime<Utc>` as a human-readable relative time.
///
/// `< 60s` → `"just now"`, then `"5m ago"`, `"3h ago"`, `"2d ago"`,
/// otherwise the absolute date `"%b %d, %Y"`.
pub fn format_relative_time_dt(ts: &DateTime<Utc>) -> String {
    let dur = Utc::now().signed_duration_since(*ts);
    if dur.num_seconds() < 60 {
        "just now".to_string()
    } else if dur.num_minutes() < 60 {
        format!("{}m ago", dur.num_minutes())
    } else if dur.num_hours() < 24 {
        format!("{}h ago", dur.num_hours())
    } else if dur.num_days() < 7 {
        format!("{}d ago", dur.num_days())
    } else {
        ts.format("%b %d, %Y").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    #[test]
    fn test_format_size() {
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(-5), "0 B");
        assert_eq!(format_size(500), "500 B");
        assert_eq!(format_size(1024), "1.0 KB");
        assert_eq!(format_size(1536), "1.5 KB");
        assert_eq!(format_size(1048576), "1.0 MB");
        assert_eq!(format_size(1073741824), "1.0 GB");
        assert_eq!(format_size(1610612736), "1.5 GB");
        assert_eq!(format_size(1099511627776), "1.0 TB");
        // Caps at TB rather than growing past the unit table.
        assert_eq!(format_size(1125899906842624), "1024.0 TB");
    }

    #[test]
    fn test_format_relative_time_string() {
        // Unparseable input falls back to the date portion.
        assert_eq!(format_relative_time("not-a-date"), "not-a-date");
        assert_eq!(
            format_relative_time("2026-12-01T09:30:00Z leftovers"),
            "2026-12-01"
        );
        assert_eq!(format_relative_time("garbage-no-t"), "garbage-no-t");
    }

    #[test]
    fn test_format_relative_time_dt() {
        let now = Utc::now();
        assert_eq!(format_relative_time_dt(&now), "just now");

        let mins = Utc::now() - chrono::Duration::minutes(5);
        assert_eq!(format_relative_time_dt(&mins), "5m ago");

        let hours = Utc::now() - chrono::Duration::hours(3);
        assert_eq!(format_relative_time_dt(&hours), "3h ago");

        let days = Utc::now() - chrono::Duration::days(2);
        assert_eq!(format_relative_time_dt(&days), "2d ago");

        let old = Utc.with_ymd_and_hms(2024, 3, 5, 12, 0, 0).unwrap();
        assert_eq!(format_relative_time_dt(&old), "Mar 05, 2024");
    }
}
