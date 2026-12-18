//! ARA 1539 Medical Leave Notebook — core library (stdlib only).
pub mod core;
pub mod dates;
pub mod grafico;
pub mod json;
pub mod web;

pub const DEMO_JSON: &str = "{\"referenceDate\": \"2026-12-18\", \"noticeWindowDays\": 2, \"certificates\": [{\"label\": \"Flu recovery\", \"start\": \"2026-06-03\", \"days\": 5}, {\"label\": \"Knee surgery recovery\", \"start\": \"2026-09-14\", \"days\": 21}, {\"label\": \"Follow-up rest\", \"start\": \"2026-10-06\", \"days\": 4}, {\"label\": \"Dental procedure\", \"start\": \"2026-12-17\", \"days\": 2}]}";

#[derive(Debug, Clone)]
pub struct Metric { pub label: String, pub value: String }
#[derive(Debug, Clone)]
pub struct Row { pub name: String, pub detail: String, pub status: String, pub value: f64 }
#[derive(Debug, Clone)]
pub struct Summary {
    pub headline: String,
    pub status: String,
    pub metrics: Vec<Metric>,
    pub rows: Vec<Row>,
    pub actions: Vec<String>,
}
impl Summary {
    pub fn to_json(&self) -> String {
        let q = |s: &str| { let mut o = String::new(); o.push('"'); o.push_str(&json::escape(s)); o.push('"'); o };
        let metrics: Vec<String> = self.metrics.iter()
            .map(|m| "{".to_string() + &q("label") + ":" + &q(&m.label) + "," + &q("value") + ":" + &q(&m.value) + "}")
            .collect();
        let rows: Vec<String> = self.rows.iter()
            .map(|r| "{".to_string() + &q("name") + ":" + &q(&r.name) + "," + &q("detail") + ":" + &q(&r.detail)
                + "," + &q("status") + ":" + &q(&r.status) + "," + &q("value") + ":" + &r.value.to_string() + "}")
            .collect();
        let actions: Vec<String> = self.actions.iter().map(|x| q(x)).collect();
        "{".to_string() + &q("headline") + ":" + &q(&self.headline) + "," + &q("status") + ":" + &q(&self.status)
            + "," + &q("metrics") + ":[" + &metrics.join(",") + "]," + &q("rows") + ":[" + &rows.join(",")
            + "]," + &q("actions") + ":[" + &actions.join(",") + "]}"
    }
}
pub fn demo_summary() -> Summary {
    core::analyze(&core::parse_input(DEMO_JSON).unwrap()).unwrap()
}
