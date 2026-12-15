const GREGORIAN_START_JDN: i64 = 2_299_161;

/// The date is supposed to be a valid date
///
/// Dates before 15 Oct 1582 are read as Julian calendar dates, and date from 5-14 Oct 1582 don't exist
pub(crate) fn gregorian_to_jdn(day: u8, month: u8, year: i32) -> i64 {
    let day = i64::from(day);
    let month = i64::from(month);
    let year = i64::from(year);

    let a = (14 - month) / 12;
    let y = year + 4800 - a;
    let m = month + 12 * a - 3;

    let gregorian = day + (153 * m + 2) / 5 + 365 * y + y / 4 - y / 100 + y / 400 - 32045;

    if gregorian < GREGORIAN_START_JDN {
        day + (153 * m + 2) / 5 + 365 * y + y / 4 - 32083
    } else {
        gregorian
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn jdn_of_1_1_2000() {
        let result = gregorian_to_jdn(1, 1, 2000);
        assert_eq!(result, 2451545);
    }

    #[test]
    fn jdn_of_1_1_1900() {
        let result = gregorian_to_jdn(1, 1, 1900);
        assert_eq!(result, 2415021);
    }

    #[test]
    fn jdn_of_15_10_1582() {
        let result = gregorian_to_jdn(15, 10, 1582);
        assert_eq!(result, 2299161);
    }

    #[test]
    fn jdn_of_4_10_1582() {
        let result = gregorian_to_jdn(4, 10, 1582);
        assert_eq!(result, 2299160);
    }
}
