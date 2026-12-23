//! Which hat goes with the day.
pub const OUTFITS: [&str; 6] = [
    "By season",
    "None",
    "Santa hat",
    "Party hat",
    "Bunny ears",
    "Witch hat",
];
/// Easter Sunday as month and day.
fn easter(year: u32) -> (u32, u32) {
    let a = year % 19;
    let (b, c) = (year / 100, year % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let n = h + l - 7 * m + 114;
    (n / 31, n % 31 + 1)
}
/// The hat to draw, or an empty name.
pub fn wear(choice: &str, year: u32, month: u32, day: u32) -> &'static str {
    if choice != OUTFITS[0] {
        return OUTFITS[2..]
            .iter()
            .find(|o| **o == choice)
            .copied()
            .unwrap_or("");
    }
    let ordinal = |(m, d): (u32, u32)| m * 31 + d;
    let sunday = ordinal(easter(year));
    match (month, day) {
        (12, 6..=26) => "Santa hat",
        (12, 31) | (1, 1) => "Party hat",
        (10, 24..=31) => "Witch hat",
        // From Good Friday to Easter Monday. All months before Easter can end have 31 days.
        date if (sunday - 2..=sunday + 1).contains(&ordinal(date)) => "Bunny ears",
        _ => "",
    }
}
#[test]
fn seasons() {
    assert_eq!(easter(2026), (4, 5));
    assert_eq!(easter(2027), (3, 28));
    assert_eq!(easter(2024), (3, 31));
    let auto = |y, m, d| wear("By season", y, m, d);
    assert_eq!(auto(2026, 12, 23), "Santa hat");
    assert_eq!(auto(2026, 12, 28), "");
    assert_eq!(auto(2027, 1, 1), "Party hat");
    assert_eq!(auto(2024, 4, 1), "Bunny ears");
    assert_eq!(auto(2026, 4, 3), "Bunny ears");
    assert_eq!(auto(2026, 4, 7), "");
    assert_eq!(auto(2026, 10, 31), "Witch hat");
    assert_eq!(wear("None", 2026, 12, 23), "");
    assert_eq!(wear("Party hat", 2026, 12, 23), "Party hat");
}
