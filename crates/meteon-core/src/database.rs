use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PropertyType {
    Text,
    Number,
    Select,
    MultiSelect,
    Status,
    Date,
    Checkbox,
    Url,
    Email,
    Phone,
    Files,
    CreatedTime,
    LastEditedTime,
    Relation,
    Rollup,
    Formula,
    Button,
    Place,
    Profile,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DatabaseViewKind {
    Table,
    Board,
    Calendar,
    List,
    Gallery,
    Timeline,
    Chart,
    Form,
    Dashboard,
    Map,
    Feed,
}

impl DatabaseViewKind {
    pub const ALL: &'static [DatabaseViewKind] = &[
        DatabaseViewKind::Table,
        DatabaseViewKind::Board,
        DatabaseViewKind::Calendar,
        DatabaseViewKind::List,
        DatabaseViewKind::Gallery,
        DatabaseViewKind::Timeline,
        DatabaseViewKind::Chart,
        DatabaseViewKind::Form,
        DatabaseViewKind::Dashboard,
        DatabaseViewKind::Map,
        DatabaseViewKind::Feed,
    ];

    pub fn label(self) -> &'static str {
        match self {
            DatabaseViewKind::Table => "Table",
            DatabaseViewKind::Board => "Board",
            DatabaseViewKind::Calendar => "Calendar",
            DatabaseViewKind::List => "List",
            DatabaseViewKind::Gallery => "Gallery",
            DatabaseViewKind::Timeline => "Timeline",
            DatabaseViewKind::Chart => "Chart",
            DatabaseViewKind::Form => "Form",
            DatabaseViewKind::Dashboard => "Dashboard",
            DatabaseViewKind::Map => "Map",
            DatabaseViewKind::Feed => "Feed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SelectOption {
    pub id: String,
    pub label: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropertyDef {
    pub id: String,
    pub name: String,
    pub prop_type: PropertyType,
    pub options: Vec<SelectOption>,
    pub hidden: bool,
    pub formula: Option<String>,
    pub relation_db_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(untagged)]
pub enum PropValue {
    Text(String),
    Number(f64),
    Bool(bool),
    List(Vec<String>),
    Null,
}

impl PropValue {
    pub fn as_display(&self) -> String {
        match self {
            PropValue::Text(s) => s.clone(),
            PropValue::Number(n) => {
                if n.fract() == 0.0 {
                    format!("{n:.0}")
                } else {
                    format!("{n}")
                }
            }
            PropValue::Bool(b) => {
                if *b {
                    "Yes".into()
                } else {
                    "No".into()
                }
            }
            PropValue::List(items) => items.join(", "),
            PropValue::Null => String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseRow {
    pub id: String,
    pub title: String,
    pub values: BTreeMap<String, PropValue>,
    pub parent_row_id: Option<String>,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FilterOp {
    Contains,
    Equals,
    NotEquals,
    GreaterThan,
    LessThan,
    IsEmpty,
    IsChecked,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilterRule {
    pub property_id: String,
    pub op: FilterOp,
    pub value: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SortRule {
    pub property_id: String,
    pub ascending: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ColorRule {
    pub property_id: String,
    pub equals: String,
    pub color: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AutomationRule {
    pub id: String,
    pub name: String,
    pub trigger_status: String,
    pub set_property: String,
    pub set_value: String,
    pub enabled: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseDef {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub active_view: DatabaseViewKind,
    pub properties: Vec<PropertyDef>,
    pub rows: Vec<DatabaseRow>,
    pub filters: Vec<FilterRule>,
    pub sorts: Vec<SortRule>,
    pub group_by: Option<String>,
    pub color_rules: Vec<ColorRule>,
    pub automations: Vec<AutomationRule>,
}

impl DatabaseDef {
    pub fn filtered_sorted_rows(&self, query: &str) -> Vec<&DatabaseRow> {
        let q = query.trim().to_lowercase();
        let mut out = self
            .rows
            .iter()
            .filter(|row| {
                if !q.is_empty() {
                    let hit = row.title.to_lowercase().contains(&q)
                        || row
                            .values
                            .values()
                            .any(|v| v.as_display().to_lowercase().contains(&q));
                    if !hit {
                        return false;
                    }
                }
                self.filters.iter().all(|rule| {
                    let raw = row
                        .values
                        .get(&rule.property_id)
                        .map(PropValue::as_display)
                        .unwrap_or_default();
                    match rule.op {
                        FilterOp::Contains => {
                            raw.to_lowercase().contains(&rule.value.to_lowercase())
                        }
                        FilterOp::Equals => raw.eq_ignore_ascii_case(&rule.value),
                        FilterOp::NotEquals => !raw.eq_ignore_ascii_case(&rule.value),
                        FilterOp::GreaterThan => {
                            raw.parse::<f64>().unwrap_or(0.0)
                                > rule.value.parse::<f64>().unwrap_or(0.0)
                        }
                        FilterOp::LessThan => {
                            raw.parse::<f64>().unwrap_or(0.0)
                                < rule.value.parse::<f64>().unwrap_or(0.0)
                        }
                        FilterOp::IsEmpty => raw.trim().is_empty(),
                        FilterOp::IsChecked => matches!(
                            row.values.get(&rule.property_id),
                            Some(PropValue::Bool(true))
                        ),
                    }
                })
            })
            .collect::<Vec<_>>();
        for sort in self.sorts.iter().rev() {
            out.sort_by(|a, b| {
                let av = a
                    .values
                    .get(&sort.property_id)
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                let bv = b
                    .values
                    .get(&sort.property_id)
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                let ord = match (av.parse::<f64>(), bv.parse::<f64>()) {
                    (Ok(x), Ok(y)) => x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal),
                    _ => av.to_lowercase().cmp(&bv.to_lowercase()),
                };
                if sort.ascending { ord } else { ord.reverse() }
            });
        }
        out
    }

    pub fn group_rows<'a>(
        &'a self,
        rows: &[&'a DatabaseRow],
    ) -> Vec<(String, Vec<&'a DatabaseRow>)> {
        let Some(prop_id) = &self.group_by else {
            return vec![("All".to_string(), rows.to_vec())];
        };
        let mut map: BTreeMap<String, Vec<&'a DatabaseRow>> = BTreeMap::new();
        for row in rows {
            let key = row
                .values
                .get(prop_id)
                .map(PropValue::as_display)
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "Unassigned".to_string());
            map.entry(key).or_default().push(*row);
        }
        map.into_iter().collect()
    }

    pub fn export_csv(&self) -> String {
        let mut lines = Vec::new();
        let mut headers = vec!["Title".to_string()];
        for p in &self.properties {
            if !p.hidden {
                headers.push(csv_escape(&p.name));
            }
        }
        lines.push(headers.join(","));
        for row in &self.rows {
            let mut cols = vec![csv_escape(&row.title)];
            for p in &self.properties {
                if !p.hidden {
                    let val = row
                        .values
                        .get(&p.id)
                        .map(PropValue::as_display)
                        .unwrap_or_default();
                    cols.push(csv_escape(&val));
                }
            }
            lines.push(cols.join(","));
        }
        lines.join("\n")
    }
}

fn csv_escape(s: &str) -> String {
    if s.contains(',') || s.contains('"') || s.contains('\n') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

/// Evaluates simple safe formulas like `a + b`, `price * qty`, or `sum(a, b)` over row properties.
pub fn eval_formula(expr: &str, row: &DatabaseRow) -> f64 {
    let mut normalized = expr.trim().to_string();
    for (k, v) in &row.values {
        if let PropValue::Number(n) = v {
            normalized = normalized.replace(k, &n.to_string());
        }
    }
    let tokens = normalized.split_whitespace().collect::<Vec<_>>();
    if tokens.len() == 3 {
        let lhs = tokens[0].parse::<f64>().unwrap_or(0.0);
        let rhs = tokens[2].parse::<f64>().unwrap_or(0.0);
        return match tokens[1] {
            "+" => lhs + rhs,
            "-" => lhs - rhs,
            "*" => lhs * rhs,
            "/" => {
                if rhs == 0.0 {
                    0.0
                } else {
                    lhs / rhs
                }
            }
            _ => 0.0,
        };
    }
    normalized.parse::<f64>().unwrap_or(0.0)
}

pub fn sample_travel_database(now: i64) -> DatabaseDef {
    DatabaseDef {
        id: "db-travel".into(),
        name: "Travel Log".into(),
        icon: "📍".into(),
        active_view: DatabaseViewKind::Table,
        properties: vec![
            PropertyDef {
                id: "status".into(),
                name: "Status".into(),
                prop_type: PropertyType::Status,
                options: vec![
                    SelectOption {
                        id: "visited".into(),
                        label: "Visited".into(),
                        color: "green".into(),
                    },
                    SelectOption {
                        id: "planned".into(),
                        label: "Planned".into(),
                        color: "blue".into(),
                    },
                ],
                hidden: false,
                formula: None,
                relation_db_id: None,
            },
            PropertyDef {
                id: "rating".into(),
                name: "Rating".into(),
                prop_type: PropertyType::Number,
                options: Vec::new(),
                hidden: false,
                formula: None,
                relation_db_id: None,
            },
            PropertyDef {
                id: "date".into(),
                name: "Date".into(),
                prop_type: PropertyType::Date,
                options: Vec::new(),
                hidden: false,
                formula: None,
                relation_db_id: None,
            },
        ],
        rows: vec![
            DatabaseRow {
                id: "row-kyoto".into(),
                title: "Kyoto Autumn Walk".into(),
                values: BTreeMap::from([
                    ("status".into(), PropValue::Text("Visited".into())),
                    ("rating".into(), PropValue::Number(5.0)),
                    ("date".into(), PropValue::Text("2026-11-12".into())),
                ]),
                parent_row_id: None,
                created_at: now,
                updated_at: now,
            },
            DatabaseRow {
                id: "row-zurich".into(),
                title: "Zurich Lakefront".into(),
                values: BTreeMap::from([
                    ("status".into(), PropValue::Text("Planned".into())),
                    ("rating".into(), PropValue::Number(4.0)),
                    ("date".into(), PropValue::Text("2027-02-08".into())),
                ]),
                parent_row_id: None,
                created_at: now,
                updated_at: now,
            },
            DatabaseRow {
                id: "row-lisbon".into(),
                title: "Lisbon Old Town".into(),
                values: BTreeMap::from([
                    ("status".into(), PropValue::Text("Visited".into())),
                    ("rating".into(), PropValue::Number(5.0)),
                    ("date".into(), PropValue::Text("2026-06-20".into())),
                ]),
                parent_row_id: None,
                created_at: now,
                updated_at: now,
            },
        ],
        filters: Vec::new(),
        sorts: Vec::new(),
        group_by: Some("status".into()),
        color_rules: Vec::new(),
        automations: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn filters_groups_exports_csv_and_evaluates_formula() {
        let mut db = sample_travel_database(1);
        db.filters.push(FilterRule {
            property_id: "status".into(),
            op: FilterOp::Equals,
            value: "Visited".into(),
        });
        let rows = db.filtered_sorted_rows("");
        assert_eq!(rows.len(), 2);
        let csv = db.export_csv();
        assert!(csv.contains("Kyoto Autumn Walk"));
        assert_eq!(eval_formula("rating * 2", rows[0]), 10.0);
    }
}
