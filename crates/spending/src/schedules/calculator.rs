use anyhow::{anyhow, Result};
use chrono::{DateTime, Datelike, Duration, NaiveDate, TimeZone, Utc};
use chrono_tz::Tz;

use super::ScheduleFrequency;

pub fn occurrences_between(
    anchor: NaiveDate,
    frequency: ScheduleFrequency,
    interval: u32,
    from: NaiveDate,
    through: NaiveDate,
    schedule_end: Option<NaiveDate>,
) -> Vec<NaiveDate> {
    if interval == 0 || from > through {
        return Vec::new();
    }
    let effective_end = schedule_end.map_or(through, |end| end.min(through));
    if anchor > effective_end {
        return Vec::new();
    }

    let mut output = Vec::new();
    let mut index = 0_u32;
    while let Some(date) = occurrence_at(anchor, frequency, interval, index) {
        if date > effective_end {
            break;
        }
        if date >= from {
            output.push(date);
        }
        index = index.saturating_add(1);
        if index == u32::MAX {
            break;
        }
    }
    output
}

pub fn next_after(
    anchor: NaiveDate,
    frequency: ScheduleFrequency,
    interval: u32,
    date: NaiveDate,
) -> Option<NaiveDate> {
    if interval == 0 {
        return None;
    }
    let mut index = 0_u32;
    loop {
        let occurrence = occurrence_at(anchor, frequency, interval, index)?;
        if occurrence > date {
            return Some(occurrence);
        }
        index = index.checked_add(1)?;
    }
}

pub fn local_noon_utc(date: NaiveDate, timezone: &str) -> Result<DateTime<Utc>> {
    let timezone = timezone
        .parse::<Tz>()
        .map_err(|_| anyhow!("invalid IANA timezone: {timezone}"))?;
    timezone
        .with_ymd_and_hms(date.year(), date.month(), date.day(), 12, 0, 0)
        .single()
        .map(|value| value.with_timezone(&Utc))
        .ok_or_else(|| anyhow!("could not resolve local schedule date {date}"))
}

fn occurrence_at(
    anchor: NaiveDate,
    frequency: ScheduleFrequency,
    interval: u32,
    index: u32,
) -> Option<NaiveDate> {
    let step = interval.checked_mul(index)?;
    match frequency {
        ScheduleFrequency::Daily => anchor.checked_add_signed(Duration::days(i64::from(step))),
        ScheduleFrequency::Weekly => anchor.checked_add_signed(Duration::weeks(i64::from(step))),
        ScheduleFrequency::Monthly => add_months(anchor, step),
        ScheduleFrequency::Yearly => add_months(anchor, step.checked_mul(12)?),
    }
}

fn add_months(anchor: NaiveDate, months: u32) -> Option<NaiveDate> {
    let anchor_month = i64::from(anchor.year()) * 12 + i64::from(anchor.month0());
    let target_month = anchor_month.checked_add(i64::from(months))?;
    let year = i32::try_from(target_month.div_euclid(12)).ok()?;
    let month = u32::try_from(target_month.rem_euclid(12)).ok()? + 1;
    let target_last_day = last_day_of_month(year, month)?;
    let day = if anchor.day() == last_day_of_month(anchor.year(), anchor.month())? {
        target_last_day
    } else {
        anchor.day().min(target_last_day)
    };
    NaiveDate::from_ymd_opt(year, month, day)
}

fn last_day_of_month(year: i32, month: u32) -> Option<u32> {
    let (next_year, next_month) = if month == 12 {
        (year.checked_add(1)?, 1)
    } else {
        (year, month + 1)
    };
    NaiveDate::from_ymd_opt(next_year, next_month, 1)?
        .checked_sub_signed(Duration::days(1))
        .map(|date| date.day())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn date(value: &str) -> NaiveDate {
        NaiveDate::parse_from_str(value, "%Y-%m-%d").unwrap()
    }

    #[test]
    fn daily_weekly_and_interval_schedules_are_deterministic() {
        assert_eq!(
            occurrences_between(
                date("2026-01-01"),
                ScheduleFrequency::Daily,
                2,
                date("2026-01-01"),
                date("2026-01-07"),
                None,
            ),
            vec![
                date("2026-01-01"),
                date("2026-01-03"),
                date("2026-01-05"),
                date("2026-01-07")
            ]
        );
        assert_eq!(
            occurrences_between(
                date("2026-01-05"),
                ScheduleFrequency::Weekly,
                2,
                date("2026-01-01"),
                date("2026-02-15"),
                None,
            ),
            vec![date("2026-01-05"), date("2026-01-19"), date("2026-02-02")]
        );
    }

    #[test]
    fn month_end_anchor_stays_at_month_end() {
        assert_eq!(
            occurrences_between(
                date("2024-01-31"),
                ScheduleFrequency::Monthly,
                1,
                date("2024-01-01"),
                date("2024-04-30"),
                None,
            ),
            vec![
                date("2024-01-31"),
                date("2024-02-29"),
                date("2024-03-31"),
                date("2024-04-30")
            ]
        );
    }

    #[test]
    fn leap_day_yearly_schedule_recovers_in_leap_years() {
        assert_eq!(
            occurrences_between(
                date("2024-02-29"),
                ScheduleFrequency::Yearly,
                1,
                date("2024-01-01"),
                date("2028-12-31"),
                None,
            ),
            vec![
                date("2024-02-29"),
                date("2025-02-28"),
                date("2026-02-28"),
                date("2027-02-28"),
                date("2028-02-29")
            ]
        );
    }

    #[test]
    fn local_noon_survives_dst_boundaries() {
        let before = local_noon_utc(date("2026-03-07"), "America/Vancouver").unwrap();
        let after = local_noon_utc(date("2026-03-08"), "America/Vancouver").unwrap();
        assert_eq!((after - before).num_hours(), 23);
        assert_eq!(after.date_naive(), date("2026-03-08"));
    }
}
