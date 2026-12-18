
// Civil date helpers (Howard Hinnant's algorithms), no external crates.
pub fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}
pub fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}
pub fn parse_date(s: &str) -> Result<i64, String> {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3 { return Err(format!("date must be YYYY-MM-DD: {}", s)); }
    let y: i64 = p[0].parse().map_err(|_| "bad year")?;
    let m: i64 = p[1].parse().map_err(|_| "bad month")?;
    let d: i64 = p[2].parse().map_err(|_| "bad day")?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) { return Err("date out of range".into()); }
    Ok(days_from_civil(y, m, d))
}
pub fn fmt_date(days: i64) -> String {
    let (y, m, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}", y, m, d)
}
pub fn add_months(days: i64, months: i64) -> i64 {
    let (y, m, d) = civil_from_days(days);
    let total = y * 12 + (m - 1) + months;
    let (ny, nm) = (total.div_euclid(12), total.rem_euclid(12) + 1);
    // Clamp day to month length via round-trip check.
    let mut nd = d;
    loop {
        let cand = days_from_civil(ny, nm, nd);
        let (_, cm, cd) = civil_from_days(cand);
        if cm == nm && cd == nd { return cand; }
        nd -= 1;
    }
}
