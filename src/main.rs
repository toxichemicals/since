use chrono::{DateTime, Datelike, Local, NaiveDate, NaiveTime, TimeDelta};

/// Computes complete elapsed calendar months and the remaining `DateTime`
/// after advancing `start` by those whole months.
/// Clamps the day of month when a target month has fewer days (e.g., Jan 31 -> Feb 28).
fn elapsed_calendar_months(
    start: DateTime<Local>,
    end: DateTime<Local>,
) -> (i32, DateTime<Local>) {
    if end < start {
        return (0, start);
    }

    let mut months =
        (end.year() - start.year()) * 12 + (end.month() as i32 - start.month() as i32);

    let add_months = |dt: DateTime<Local>, m: i32| -> DateTime<Local> {
        let total_months = dt.year() * 12 + (dt.month() as i32 - 1) + m;
        let year = total_months.div_euclid(12);
        let month = total_months.rem_euclid(12) as u32 + 1;

        let last_day = NaiveDate::from_ymd_opt(year, month, 1)
            .expect("valid month start")
            .with_day(1)
            .and_then(|_| {
                let next_m = if month == 12 { 1 } else { month + 1 };
                let next_y = if month == 12 { year + 1 } else { year };
                NaiveDate::from_ymd_opt(next_y, next_m, 1)
                    .map(|d| d.pred_opt().expect("valid prev day").day())
            })
            .expect("valid month length");

        let day = dt.day().min(last_day);
        let naive = NaiveDate::from_ymd_opt(year, month, day)
            .expect("valid clamped date")
            .and_time(dt.time());

        naive
            .and_local_timezone(dt.timezone())
            .single()
            .or_else(|| {
                naive
                    .and_local_timezone(dt.timezone())
                    .earliest()
            })
            .expect("valid local datetime")
    };

    if months > 0 && add_months(start, months) > end {
        months -= 1;
    }

    let anchor = add_months(start, months);
    (months, anchor)
}

fn main() {
    let now: DateTime<Local> = Local::now();

    let target_date = NaiveDate::from_ymd_opt(2026, 9, 3).expect("Invalid target date");
    let target_time = NaiveTime::from_hms_opt(9, 7, 34).expect("Invalid target time");
    let target_naive = target_date.and_time(target_time);

    let start: DateTime<Local> = target_naive
        .and_local_timezone(Local)
        .single()
        .or_else(|| target_naive.and_local_timezone(Local).earliest())
        .expect("Could not resolve local datetime for target");

    let total_delta: TimeDelta = now.signed_duration_since(start);

    // 1. Calendar-accurate months (respects 30/31-day month lengths)
    let (months_since, month_anchor) = elapsed_calendar_months(start, now);

    // 2. Weeks since with decimal (based on total elapsed seconds / 604,800s per week)
    let total_seconds = total_delta.num_seconds();
    let weeks_decimal = total_seconds as f64 / 604_800.0;

    // 3. Total elapsed days, hours, and seconds
    let days_since = total_delta.num_days();
    let hours_since = total_delta.num_hours();
    let seconds_since = total_seconds;

    // 4. Elegant breakdown: [Months] [Weeks 1-3, 4th adds to month] [Days] [Hours] [Seconds]
    let after_months: TimeDelta = now.signed_duration_since(month_anchor);
    let rem_days_total = after_months.num_days();
    let mut rem_months = months_since;
    let mut rem_weeks = rem_days_total / 7;
    let rem_days = rem_days_total % 7;

    // Roll 4+ weeks into an extra month
    if rem_weeks >= 4 {
        rem_months += (rem_weeks / 4) as i32;
        rem_weeks %= 4;
    }

    let after_days = after_months - TimeDelta::days(rem_days_total);
    let rem_hours = after_days.num_hours();
    let after_hours = after_days - TimeDelta::hours(rem_hours);
    let rem_seconds = after_hours.num_seconds();

    println!("From: {}", start);
    println!("Now:  {}", now);
    println!("---");
    println!("Months since (calendar-accurate): {}", months_since);
    println!("Weeks since (decimal):            {:.2}", weeks_decimal);
    println!("Days since:                       {}", days_since);
    println!("Hours since:                      {}", hours_since);
    println!("Seconds since:                    {}", seconds_since);
    println!(
        "Elegant:                          {}m {}w {}d {}h {}s",
        rem_months, rem_weeks, rem_days, rem_hours, rem_seconds
    );
}

