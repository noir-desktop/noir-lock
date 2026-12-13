const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];

pub fn format_clock(hour: u32, minute: u32) -> String {
    format!("{hour:02}:{minute:02}")
}

pub fn format_date(day_of_week: u32, month: u32, day: u32) -> String {
    let weekday = WEEKDAYS
        .get(day_of_week.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("Monday");
    let month = MONTHS
        .get(month.saturating_sub(1) as usize)
        .copied()
        .unwrap_or("January");
    format!("{weekday}, {month} {day}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clock_pads_single_digits() {
        assert_eq!(format_clock(15, 42), "15:42");
        assert_eq!(format_clock(7, 5), "07:05");
        assert_eq!(format_clock(0, 0), "00:00");
    }

    #[test]
    fn date_uses_english_names_without_padded_day() {
        assert_eq!(format_date(6, 12, 12), "Saturday, December 12");
        assert_eq!(format_date(1, 1, 5), "Monday, January 5");
    }

    #[test]
    fn tuesday_maps_from_glib_day_of_week() {
        assert_eq!(format_date(2, 3, 4), "Tuesday, March 4");
    }
}
