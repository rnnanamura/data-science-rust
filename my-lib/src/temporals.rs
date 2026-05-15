
use chrono::{DateTime, NaiveDateTime, Duration, Utc, Local, FixedOffset, TimeZone};

/// parse a naive datetime from an iso formatted string (without timezone)
pub fn parse_naive(datetime: &str) -> NaiveDateTime {
    NaiveDateTime::parse_from_str(datetime, "%Y-%m-%dT%H:%M:%S").expect("Failed to parse datetime {datetime}")
}

/// format a naive datetime into a human-readable string
pub fn format_naive(datetime: NaiveDateTime) -> String {
    datetime.format("%Y-%m-%dT%H:%M:%S").to_string()
}

/// convert a naive datetime to a timezone-aware datetime using a fixed offset
/// this represents the mapping t = d + with a fixed offset
pub fn timezone_from_naive(dt: NaiveDateTime, offset_secs: i32) -> DateTime<FixedOffset> {
    let fixed_offset = FixedOffset::east_opt(offset_secs).expect("Invalid offset");
    fixed_offset.from_local_datetime(&dt).single().expect("Invalid datetime with given offset")
}

/// computes the intervals (differences)  between consecutive timestamps
pub fn compute_intervals(timestamps: &Vec<DateTime<FixedOffset>>) -> Vec<Duration> {
    timestamps.windows(2).map(|w| w[1] - w[0]).collect()
}

/// Calculates the average duration (in seconds) from a slice of duractions.
pub fn average_duration(durations: &[Duration]) -> f64 {
    let total_seconds: i64 = durations.iter().map(|d| d.num_seconds()).sum();
    total_seconds as f64 / (durations.len() as f64)
}



#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_naive() {
        let datetime = "2023-01-01T00:00:00";
        let naive_datetime = parse_naive(datetime);
        println!("Naive Datetime: {} from {}", naive_datetime, datetime);
        assert_eq!(format_naive(naive_datetime), datetime);

        let formatted_naive = format_naive(naive_datetime);
        println!("Formatted Naive Datetime: {}", formatted_naive);
        assert_eq!(formatted_naive, datetime);

        // handling timezone: convert naive datetime to timezone-aware datetime
        let dt_with_tz = timezone_from_naive(naive_datetime, 3600); // +1hr
        println!("Timezone-aware Datetime: {}", dt_with_tz);
        assert_eq!(dt_with_tz.offset().local_minus_utc(), 3600);

        // temporal computations: add a duiration to a timestamp
        let added_duration = Duration::days(1) + Duration::hours(2);
        let new_dt = dt_with_tz + added_duration;
        println!("New Datetime: {}", new_dt);
        assert_eq!(new_dt.offset().local_minus_utc(), 3600);

        // difference between two timestamps (t2 - t1)
        let diff = new_dt - dt_with_tz;
        println!("Difference: {} seconds", diff.num_seconds());
        assert_eq!(diff.num_seconds(), 3600 * 26);

        // demonstration of morphism in parsing and formatting:
        // parse an RFC3339 formatted string then format it back.
        let rfc3339_str = "2026-10-12T13:30:00+01:00";
        let dt_rfc3339 = DateTime::parse_from_rfc3339(rfc3339_str).expect("Failed to parse RFC3339 string");
        let formatted_rfc3339 = dt_rfc3339.to_rfc3339();
        assert_eq!(formatted_rfc3339, rfc3339_str);
        println!("Parsed and Formatted RFC3339: {}", formatted_rfc3339);
        assert_eq!(formatted_rfc3339, rfc3339_str);

        // Structural Analysis of Temporal Patterns:
        // Create a vector of timestamps at 15-min interval.
        let mut timestamps = Vec::new();
        for i in 0..5 {
            timestamps.push(dt_with_tz + Duration::minutes(i * 15));
        }
        println!("\nTimestamps for Structural Analysis");
        for (i, ts) in timestamps.iter().enumerate() {
            println!("Timestamp {}: {}", i, ts);
        }

        // compute the inter-event intervals t_i = t_{i+1} - t_i.as
        let intervals = compute_intervals(&timestamps);
        println!("\nInter-event intervals:");
        for (i, interval) in intervals.iter().enumerate() {
            println!("Interval {}: {} seconds", i, interval.num_seconds());
            assert_eq!(interval.num_seconds(), 900);
        }

        // calculate and output the average interval duration
        let avg_interval = average_duration(&intervals);
        println!("\nAverage interval duration: {} seconds", avg_interval);
        assert_eq!(avg_interval, 900.0);

        // handling local datetime to illustrate timezone effects (e.g., DST Considerations)
        let local_datetime: DateTime<Local> = Local::now();
        println!("\nLocal Datetime: {}", local_datetime);
        assert!(local_datetime.offset().local_minus_utc() != 0);
    }
}