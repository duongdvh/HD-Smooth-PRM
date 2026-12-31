//! Vietnamese lunar dates for civil dates 1901–2100, calculated at UTC+7.
//! The table is generated from astronomical events once, not at runtime.
use crate::date::Date;
use serde::{Deserialize, Serialize};

include!("lunar_years.rs");

pub const UTC_OFFSET: i64 = 7 * 3600;
pub fn vietnam_day(utc: i64) -> Date {
    Date::of(utc.saturating_add(UTC_OFFSET))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LunarDate {
    pub year: i32,
    pub month: u8,
    pub day: u8,
    pub leap: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Repeat {
    Monthly { day: u8 },
    Yearly { month: u8, day: u8, leap: bool },
}
impl Repeat {
    pub fn matches(self, date: LunarDate) -> bool {
        match self {
            Self::Monthly { day } => date.day == day,
            Self::Yearly { month, day, leap } => (date.month, date.day, date.leap) == (month, day, leap),
        }
    }
    pub fn annually(date: LunarDate) -> Self {
        Self::Yearly { month: date.month, day: date.day, leap: date.leap }
    }
    /// A yearly series starts on the selected date; a monthly series starts at the next matching day.
    pub fn first_from_selection(self, selected: Date) -> Option<Date> {
        let days = if matches!(self, Self::Monthly { .. }) { 31 } else { 0 };
        (0..=days).map(|n| selected.add(n)).find(|d| convert(*d).is_some_and(|l| self.matches(l)))
    }
}

pub fn convert(date: Date) -> Option<LunarDate> {
    if !(1901..=2100).contains(&date.y) || !(1..=12).contains(&date.m) || !(1..=date.month_len()).contains(&date.d) {
        return None;
    }
    let mut year = date.y;
    let mut remaining = date.days() - Date::new(year, 1, 1).days() - i64::from(YEARS[(year - 1900) as usize].0);
    if remaining < 0 {
        year -= 1;
        remaining = date.days() - Date::new(year, 1, 1).days() - i64::from(YEARS[(year - 1900) as usize].0);
    }
    let (_, leap_month, mask) = YEARS[(year - 1900) as usize];
    let mut month = 1;
    for i in 0..12 + usize::from(leap_month != 0) {
        let length = 29 + i64::from((mask >> i) & 1);
        let leap = leap_month != 0 && i == usize::from(leap_month);
        if remaining < length {
            return Some(LunarDate { year, month, day: (remaining + 1) as u8, leap });
        }
        remaining -= length;
        if leap_month == 0 || i + 1 != usize::from(leap_month) {
            month += 1;
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn day(y: i32, m: u8, d: u8) -> Date {
        Date::new(y, m, d)
    }

    #[test]
    fn vietnamese_new_year_and_leap_month() {
        for (y, m, d) in [(2025, 1, 29), (2026, 2, 17), (2027, 2, 6)] {
            assert_eq!(convert(day(y, m, d)), Some(LunarDate { year: y, month: 1, day: 1, leap: false }));
            let end = convert(day(y, m, d).add(-1)).unwrap();
            assert_eq!((end.year, end.month, end.day, end.leap), (y - 1, 12, 29, false));
        }
        assert_eq!(convert(day(2025, 7, 25)), Some(LunarDate { year: 2025, month: 6, day: 1, leap: true }));
        assert_eq!(convert(day(2025, 8, 23)), Some(LunarDate { year: 2025, month: 7, day: 1, leap: false }));
        assert_eq!(convert(day(2025, 6, 25)), Some(LunarDate { year: 2025, month: 6, day: 1, leap: false }));
        // China has a different New Year in 1985: in UTC+7 it was January 21.
        assert_eq!(convert(day(1985, 1, 21)), Some(LunarDate { year: 1985, month: 1, day: 1, leap: false }));
    }

    #[test]
    fn repeats_distinguish_regular_and_leap_months() {
        let ordinary = Repeat::Yearly { month: 6, day: 1, leap: false };
        let leap = Repeat::Yearly { month: 6, day: 1, leap: true };
        let monthly = Repeat::Monthly { day: 1 };
        for date in [day(2025, 6, 25), day(2025, 7, 25)] {
            let l = convert(date).unwrap();
            assert!(monthly.matches(l));
            assert_eq!(ordinary.matches(l), !l.leap);
            assert_eq!(leap.matches(l), l.leap);
        }
        assert!(!Repeat::Monthly { day: 15 }.matches(convert(day(2025, 7, 25)).unwrap()));
        assert!(Repeat::Monthly { day: 15 }.matches(convert(day(2025, 8, 8)).unwrap()));
        assert_eq!(monthly.first_from_selection(day(2025, 7, 24)), Some(day(2025, 7, 25)));
        assert_eq!(Repeat::Monthly { day: 15 }.first_from_selection(day(2025, 7, 25)), Some(day(2025, 8, 8)));
        assert_eq!(ordinary.first_from_selection(day(2025, 7, 25)), None);
        assert_eq!(leap.first_from_selection(day(2025, 7, 25)), Some(day(2025, 7, 25)));
        assert!(!Repeat::Yearly { month: 6, day: 30, leap: true }.matches(convert(day(2025, 8, 23)).unwrap()));
    }

    #[test]
    fn vietnam_clock_boundary_is_independent_of_windows_timezone() {
        let midnight = day(2026, 2, 17).at(0) - UTC_OFFSET;
        assert_eq!(vietnam_day(midnight - 1), day(2026, 2, 16));
        assert_eq!(vietnam_day(midnight), day(2026, 2, 17));
    }

    #[test]
    fn all_supported_days_are_contiguous() {
        let first = day(1901, 1, 1);
        let last = day(2100, 12, 31);
        let mut before = convert(first).unwrap();
        for n in 1..=last.days() - first.days() {
            let next = convert(first.add(n)).unwrap();
            if next.day == 1 {
                assert!([29, 30].contains(&before.day));
                if next.leap {
                    assert!(!before.leap && before.month == next.month && before.year == next.year);
                } else if before.month == 12 {
                    assert_eq!((next.year, next.month), (before.year + 1, 1));
                } else {
                    assert_eq!((next.year, next.month), (before.year, before.month + 1));
                }
            } else {
                assert_eq!(next, LunarDate { day: before.day + 1, ..before });
                assert!(next.day <= 30);
            }
            before = next;
        }
    }

    #[test]
    fn dates_outside_supported_range_have_no_lunar_value() {
        for d in [day(1900, 12, 31), day(2101, 1, 1), day(2026, 2, 30), day(2026, 0, 1)] {
            assert_eq!(convert(d), None);
        }
    }
}
