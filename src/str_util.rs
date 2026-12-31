// str_util.rs

use crate::*;

const TS_FMT_LONG: &str = "%Y-%m-%d %H:%M:%S";
const TS_FMT_SHORT: &str = "%b %d %H:%M";
const TS_FMT_SHORT_YEAR: &str = "%Y %b %d %H:%M";
const TS_NONE: &str = "(none)";

pub fn ts_fmt(fmt: &str, ts: i64, tz: &TimeZone) -> String {
    if ts == 0 {
        TS_NONE.to_string()
    } else {
        Timestamp::from_second(ts).map_or_else(
            |_| TS_NONE.to_string(),
            |ts| ts.to_zoned_datetime(tz.clone()).strftime(fmt).to_string(),
        )
    }
}

/// Finds a timezone by its IANA name. The system's data is preferred as it gets updated, but it may be missing or lack
/// some names. Jiff uses its bundled data by itself only if the system has none at all.
pub fn find_timezone(name: &str) -> anyhow::Result<TimeZone> {
    Ok(TimeZone::get(name).or_else(|_| TimeZoneDatabase::bundled().get(name))?)
}

pub trait TimeStampFormats {
    fn ts_long(self) -> String;
    fn ts_short(self) -> String;
    fn ts_short_y(self) -> String;
    fn ts_long_tz(self, tz: &TimeZone) -> String;
    fn ts_short_tz(self, tz: &TimeZone) -> String;
    fn ts_short_y_tz(self, tz: &TimeZone) -> String;
}
impl TimeStampFormats for i64 {
    fn ts_long(self) -> String {
        ts_fmt(TS_FMT_LONG, self, &TimeZone::UTC)
    }

    fn ts_short(self) -> String {
        ts_fmt(TS_FMT_SHORT, self, &TimeZone::UTC)
    }

    fn ts_short_y(self) -> String {
        ts_fmt(TS_FMT_SHORT_YEAR, self, &TimeZone::UTC)
    }
    fn ts_long_tz(self, tz: &TimeZone) -> String {
        ts_fmt(TS_FMT_LONG, self, tz)
    }

    fn ts_short_tz(self, tz: &TimeZone) -> String {
        ts_fmt(TS_FMT_SHORT, self, tz)
    }

    fn ts_short_y_tz(self, tz: &TimeZone) -> String {
        ts_fmt(TS_FMT_SHORT_YEAR, self, tz)
    }
}

pub trait EscEtLtGt {
    fn esc_et_lt_gt(self) -> String;
}
impl EscEtLtGt for &str {
    fn esc_et_lt_gt(self) -> String {
        self.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
    }
}

pub trait EscQuot {
    fn esc_quot(self) -> String;
}
impl EscQuot for &str {
    fn esc_quot(self) -> String {
        self.replace('\"', "&quot;")
    }
}

pub trait SortDedupBr {
    fn sort_dedup_br(self) -> String;
}
impl SortDedupBr for &str {
    fn sort_dedup_br(self) -> String {
        let mut svec = self.split_whitespace().collect::<Vec<&str>>();
        svec.sort_unstable();
        svec.dedup();
        svec.join("<br>")
    }
}

pub trait StringSqlSearch {
    fn sql_search(self) -> String;
}
impl StringSqlSearch for &str {
    fn sql_search(self) -> String {
        format!("%{}%", self.to_lowercase().replace('*', "%").replace('?', "_"))
    }
}

pub trait CollapseWhiteSpace {
    fn ws_collapse(self) -> String;
}
impl CollapseWhiteSpace for &str {
    fn ws_collapse(self) -> String {
        self.split_whitespace().collect::<Vec<&str>>().join(" ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_timestamps_in_the_given_timezone_across_dst() {
        let tz = find_timezone("EET").unwrap();
        // Both are 03:30 on the day when daylight saving ends
        assert_eq!(1635640200.ts_long_tz(&tz), "2021-10-31 03:30:00");
        assert_eq!(1635643800.ts_long_tz(&tz), "2021-10-31 03:30:00");
        assert_eq!(1628419062.ts_short_tz(&tz), "Aug 08 13:37");
        assert_eq!(1628419062.ts_short_y_tz(&tz), "2021 Aug 08 13:37");
        assert_eq!(1628419062.ts_long(), "2021-08-08 10:37:42");
        assert_eq!(0.ts_long(), TS_NONE);
        assert_eq!(i64::MAX.ts_long(), TS_NONE);
    }

    #[test]
    fn finds_timezones_and_rejects_unknown_names() {
        assert!(find_timezone("Europe/Helsinki").is_ok());
        assert!(find_timezone("US/Pacific").is_ok());
        assert!(find_timezone("Europe/Nowhere").is_err());
    }
}
// EOF
