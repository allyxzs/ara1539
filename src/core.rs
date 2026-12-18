
use crate::dates::{fmt_date, parse_date};
use crate::json::{field_num, field_str, inner_objects};
use crate::{Metric, Row, Summary};

pub struct Certificate { pub label: String, pub start: i64, pub days: i64 }
pub struct Input { pub reference: i64, pub notice_window: i64, pub certificates: Vec<Certificate> }

pub fn parse_input(raw: &str) -> Result<Input, String> {
    let reference = parse_date(&field_str(raw, "referenceDate").ok_or("missing referenceDate")?)?;
    let notice_window = field_num(raw, "noticeWindowDays").unwrap_or(2.0) as i64;
    let mut certificates = Vec::new();
    for obj in inner_objects(raw) {
        if let Some(label) = field_str(&obj, "label") {
            certificates.push(Certificate {
                label,
                start: parse_date(&field_str(&obj, "start").ok_or("missing start")?)?,
                days: field_num(&obj, "days").ok_or("missing days")? as i64,
            });
        }
    }
    if certificates.is_empty() { return Err("no certificates found".into()); }
    Ok(Input { reference, notice_window, certificates })
}

pub fn analyze(input: &Input) -> Result<Summary, String> {
    let mut certs: Vec<&Certificate> = input.certificates.iter().collect();
    certs.sort_by_key(|c| c.start);
    let mut total = 0i64;
    let mut longest = 0i64;
    let mut overlaps = 0i64;
    let mut long_leaves = 0i64;
    let mut rows = Vec::new();
    let mut prev_end: Option<i64> = None;
    let mut current_return = "—".to_string();
    for c in &certs {
        if c.days <= 0 { return Err("days must be positive".into()); }
        let end = c.start + c.days - 1;
        let back = end + 1;
        total += c.days;
        longest = longest.max(c.days);
        if c.days > 15 { long_leaves += 1; }
        let overlap = prev_end.map(|pe| c.start <= pe).unwrap_or(false);
        if overlap { overlaps += 1; }
        prev_end = Some(prev_end.map(|pe| pe.max(end)).unwrap_or(end));
        let status = if overlap { "critical" }
            else if c.start <= input.reference && input.reference <= end { "active" }
            else if end < input.reference { "expired" } else { "open" };
        if status == "active" { current_return = fmt_date(back); }
        rows.push(Row {
            name: c.label.clone(),
            detail: format!("{} → {} ({}d) · back {} · notify by {}",
                fmt_date(c.start), fmt_date(end), c.days, fmt_date(back),
                fmt_date(c.start + input.notice_window)),
            status: status.into(),
            value: c.days as f64,
        });
    }
    let status = if overlaps > 0 { "critical" } else if long_leaves > 0 { "watch" } else { "ok" };
    let mut actions = vec!["notify_employer".to_string(), "keep_certificates".to_string(), "plan_return".to_string()];
    if long_leaves > 0 { actions.push("check_benefit".to_string()); }
    if overlaps > 0 { actions.push("avoid_overlap".to_string()); }
    Ok(Summary {
        headline: format!("{}d", total),
        status: status.into(),
        metrics: vec![
            Metric { label: "Total leave days".into(), value: total.to_string() },
            Metric { label: "Certificates".into(), value: certs.len().to_string() },
            Metric { label: "Longest leave".into(), value: format!("{}d", longest) },
            Metric { label: "Leaves over 15 days".into(), value: long_leaves.to_string() },
            Metric { label: "Overlaps".into(), value: overlaps.to_string() },
            Metric { label: "Current return date".into(), value: current_return },
        ],
        rows,
        actions,
    })
}
