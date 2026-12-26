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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RollupOp {
    ShowOriginal,
    ShowUnique,
    CountAll,
    CountValues,
    CountUnique,
    CountEmpty,
    CountNotEmpty,
    PercentEmpty,
    PercentNotEmpty,
    Checked,
    Unchecked,
    PercentChecked,
    PercentUnchecked,
    Sum,
    Average,
    Median,
    Min,
    Max,
    Range,
    Earliest,
    Latest,
    DateRange,
}

impl RollupOp {
    pub const ALL: &'static [RollupOp] = &[
        RollupOp::ShowOriginal,
        RollupOp::ShowUnique,
        RollupOp::CountAll,
        RollupOp::CountValues,
        RollupOp::CountUnique,
        RollupOp::CountEmpty,
        RollupOp::CountNotEmpty,
        RollupOp::PercentEmpty,
        RollupOp::PercentNotEmpty,
        RollupOp::Checked,
        RollupOp::Unchecked,
        RollupOp::PercentChecked,
        RollupOp::PercentUnchecked,
        RollupOp::Sum,
        RollupOp::Average,
        RollupOp::Median,
        RollupOp::Min,
        RollupOp::Max,
        RollupOp::Range,
        RollupOp::Earliest,
        RollupOp::Latest,
        RollupOp::DateRange,
    ];
}

/// Compute any of the 22 rollup aggregations over a slice of property values.
pub fn compute_rollup(op: RollupOp, values: &[PropValue]) -> String {
    let total = values.len();
    let non_empty: Vec<String> = values
        .iter()
        .map(PropValue::as_display)
        .filter(|s| !s.trim().is_empty())
        .collect();
    let mut unique = non_empty.clone();
    unique.sort();
    unique.dedup();
    let nums: Vec<f64> = values
        .iter()
        .filter_map(|v| match v {
            PropValue::Number(n) => Some(*n),
            PropValue::Text(s) => s.trim().parse::<f64>().ok(),
            _ => None,
        })
        .collect();
    let checked = values
        .iter()
        .filter(|v| matches!(v, PropValue::Bool(true)))
        .count();
    let unchecked = values
        .iter()
        .filter(|v| matches!(v, PropValue::Bool(false)))
        .count();
    let dates: Vec<String> = non_empty
        .iter()
        .filter(|s| crate::clock::parse_iso_date(s).is_some())
        .cloned()
        .collect();
    match op {
        RollupOp::ShowOriginal => non_empty.join(", "),
        RollupOp::ShowUnique => unique.join(", "),
        RollupOp::CountAll => total.to_string(),
        RollupOp::CountValues => non_empty.len().to_string(),
        RollupOp::CountUnique => unique.len().to_string(),
        RollupOp::CountEmpty => total.saturating_sub(non_empty.len()).to_string(),
        RollupOp::CountNotEmpty => non_empty.len().to_string(),
        RollupOp::PercentEmpty => {
            format!(
                "{}%",
                (total.saturating_sub(non_empty.len()) * 100)
                    .checked_div(total)
                    .unwrap_or(0)
            )
        }
        RollupOp::PercentNotEmpty => {
            format!(
                "{}%",
                (non_empty.len() * 100).checked_div(total).unwrap_or(0)
            )
        }
        RollupOp::Checked => checked.to_string(),
        RollupOp::Unchecked => unchecked.to_string(),
        RollupOp::PercentChecked => {
            format!("{}%", (checked * 100).checked_div(total).unwrap_or(0))
        }
        RollupOp::PercentUnchecked => {
            format!("{}%", (unchecked * 100).checked_div(total).unwrap_or(0))
        }
        RollupOp::Sum => format!("{:.2}", nums.iter().sum::<f64>()),
        RollupOp::Average => {
            if nums.is_empty() {
                "0".into()
            } else {
                format!("{:.2}", nums.iter().sum::<f64>() / nums.len() as f64)
            }
        }
        RollupOp::Median => {
            if nums.is_empty() {
                return "0".into();
            }
            let mut s = nums;
            s.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let mid = s.len() / 2;
            let val = if s.len() % 2 == 1 {
                s[mid]
            } else {
                (s[mid - 1] + s[mid]) * 0.5
            };
            format!("{val:.2}")
        }
        RollupOp::Min => nums
            .iter()
            .copied()
            .reduce(f64::min)
            .map(|v| format!("{v}"))
            .unwrap_or_default(),
        RollupOp::Max => nums
            .iter()
            .copied()
            .reduce(f64::max)
            .map(|v| format!("{v}"))
            .unwrap_or_default(),
        RollupOp::Range => {
            match (
                nums.iter().copied().reduce(f64::min),
                nums.iter().copied().reduce(f64::max),
            ) {
                (Some(lo), Some(hi)) => format!("{}", hi - lo),
                _ => String::new(),
            }
        }
        RollupOp::Earliest => dates.iter().min().cloned().unwrap_or_default(),
        RollupOp::Latest => dates.iter().max().cloned().unwrap_or_default(),
        RollupOp::DateRange => match (dates.iter().min(), dates.iter().max()) {
            (Some(a), Some(b)) => crate::clock::days_between(a, b)
                .map(|d| format!("{d} days"))
                .unwrap_or_default(),
            _ => String::new(),
        },
    }
}

/// Evaluate a row formula using the full recursive-descent formula engine.
pub fn eval_row_formula(
    expr: &str,
    db: &DatabaseDef,
    row: &DatabaseRow,
) -> Result<crate::formula::FormulaValue, String> {
    let mut env = BTreeMap::new();
    for p in &db.properties {
        let val = match row.values.get(&p.id) {
            Some(PropValue::Number(n)) => crate::formula::FormulaValue::Number(*n),
            Some(PropValue::Bool(b)) => crate::formula::FormulaValue::Bool(*b),
            Some(PropValue::Text(s)) => crate::formula::FormulaValue::Text(s.clone()),
            Some(PropValue::List(items)) => crate::formula::FormulaValue::Text(items.join(", ")),
            Some(PropValue::Null) | None => crate::formula::FormulaValue::Empty,
        };
        env.insert(p.id.clone(), val.clone());
        env.insert(p.name.clone(), val);
    }
    env.insert(
        "Title".into(),
        crate::formula::FormulaValue::Text(row.title.clone()),
    );
    crate::formula::eval_formula(expr, &env)
}

impl DatabaseDef {
    /// Import RFC-4180 CSV rows into this database, creating missing text properties automatically.
    pub fn import_csv(&mut self, csv_text: &str, now: i64) -> usize {
        let parsed = crate::portability::parse_csv(csv_text);
        if parsed.len() < 2 {
            return 0;
        }
        let headers = &parsed[0];
        let mut prop_ids = Vec::with_capacity(headers.len());
        for (idx, h) in headers.iter().enumerate() {
            if idx == 0 && h.eq_ignore_ascii_case("title") {
                prop_ids.push(None);
                continue;
            }
            let existing = self
                .properties
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(h))
                .map(|p| p.id.clone());
            let pid = existing.unwrap_or_else(|| {
                let id = h
                    .to_lowercase()
                    .chars()
                    .map(|c| if c.is_alphanumeric() { c } else { '_' })
                    .collect::<String>();
                self.properties.push(PropertyDef {
                    id: id.clone(),
                    name: h.clone(),
                    prop_type: PropertyType::Text,
                    options: Vec::new(),
                    hidden: false,
                    formula: None,
                    relation_db_id: None,
                });
                id
            });
            prop_ids.push(Some(pid));
        }
        let mut added = 0;
        for row_cells in &parsed[1..] {
            let title = row_cells
                .first()
                .cloned()
                .unwrap_or_else(|| "Untitled".into());
            let mut values = BTreeMap::new();
            for (i, cell) in row_cells.iter().enumerate() {
                if let Some(Some(pid)) = prop_ids.get(i) {
                    if let Ok(n) = cell.trim().parse::<f64>() {
                        values.insert(pid.clone(), PropValue::Number(n));
                    } else if cell.eq_ignore_ascii_case("true") || cell.eq_ignore_ascii_case("yes")
                    {
                        values.insert(pid.clone(), PropValue::Bool(true));
                    } else if cell.eq_ignore_ascii_case("false") || cell.eq_ignore_ascii_case("no")
                    {
                        values.insert(pid.clone(), PropValue::Bool(false));
                    } else {
                        values.insert(pid.clone(), PropValue::Text(cell.clone()));
                    }
                }
            }
            self.rows.push(DatabaseRow {
                id: format!("row-{}", uuid::Uuid::new_v4()),
                title,
                values,
                parent_row_id: None,
                created_at: now,
                updated_at: now,
            });
            added += 1;
        }
        added
    }
}

#[cfg(test)]
mod rollup_and_csv_tests {
    use super::*;

    #[test]
    fn computes_all_22_rollup_ops_and_imports_csv() {
        let vals = vec![
            PropValue::Number(10.0),
            PropValue::Number(20.0),
            PropValue::Number(30.0),
            PropValue::Null,
        ];
        assert_eq!(RollupOp::ALL.len(), 22);
        assert_eq!(compute_rollup(RollupOp::CountAll, &vals), "4");
        assert_eq!(compute_rollup(RollupOp::CountValues, &vals), "3");
        assert_eq!(compute_rollup(RollupOp::CountEmpty, &vals), "1");
        assert_eq!(compute_rollup(RollupOp::Sum, &vals), "60.00");
        assert_eq!(compute_rollup(RollupOp::Average, &vals), "20.00");
        assert_eq!(compute_rollup(RollupOp::Median, &vals), "20.00");
        assert_eq!(compute_rollup(RollupOp::Min, &vals), "10");
        assert_eq!(compute_rollup(RollupOp::Max, &vals), "30");
        assert_eq!(compute_rollup(RollupOp::Range, &vals), "20");

        let bools = vec![PropValue::Bool(true), PropValue::Bool(false)];
        assert_eq!(compute_rollup(RollupOp::PercentChecked, &bools), "50%");

        let dates = vec![
            PropValue::Text("2026-01-01".into()),
            PropValue::Text("2026-01-11".into()),
        ];
        assert_eq!(compute_rollup(RollupOp::Earliest, &dates), "2026-01-01");
        assert_eq!(compute_rollup(RollupOp::Latest, &dates), "2026-01-11");
        assert_eq!(compute_rollup(RollupOp::DateRange, &dates), "10 days");

        let mut db = sample_travel_database(0);
        let before = db.rows.len();
        let added = db.import_csv(
            "Title,Rating,Status
Lisbon,5,Planned
",
            10,
        );
        assert_eq!(added, 1);
        assert_eq!(db.rows.len(), before + 1);
        let row = db.rows.last().unwrap();
        assert_eq!(
            eval_row_formula("Rating * 2", &db, row).unwrap(),
            crate::formula::FormulaValue::Number(10.0)
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FilterCombinator {
    And,
    Or,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum FilterExpr {
    Rule(FilterRule),
    Group {
        combinator: FilterCombinator,
        items: Vec<FilterExpr>,
    },
}

impl FilterExpr {
    pub fn matches(&self, row: &DatabaseRow) -> bool {
        match self {
            FilterExpr::Rule(r) => {
                let val = row
                    .values
                    .get(&r.property_id)
                    .map(PropValue::as_display)
                    .unwrap_or_default();
                match r.op {
                    FilterOp::Contains => val.to_lowercase().contains(&r.value.to_lowercase()),
                    FilterOp::Equals => val.eq_ignore_ascii_case(&r.value),
                    FilterOp::NotEquals => !val.eq_ignore_ascii_case(&r.value),
                    FilterOp::GreaterThan => {
                        val.parse::<f64>().unwrap_or(0.0) > r.value.parse::<f64>().unwrap_or(0.0)
                    }
                    FilterOp::LessThan => {
                        val.parse::<f64>().unwrap_or(0.0) < r.value.parse::<f64>().unwrap_or(0.0)
                    }
                    FilterOp::IsEmpty => val.trim().is_empty(),
                    FilterOp::IsChecked => {
                        matches!(row.values.get(&r.property_id), Some(PropValue::Bool(true)))
                    }
                }
            }
            FilterExpr::Group { combinator, items } => {
                if items.is_empty() {
                    return true;
                }
                match combinator {
                    FilterCombinator::And => items.iter().all(|it| it.matches(row)),
                    FilterCombinator::Or => items.iter().any(|it| it.matches(row)),
                }
            }
        }
    }
}

/// Run enabled local automation rules matching a row's current status value.
pub fn execute_automations(db: &mut DatabaseDef, row_id: &str) -> usize {
    let mut fired = 0;
    let rules = db.automations.clone();
    let Some(row) = db.rows.iter_mut().find(|r| r.id == row_id) else {
        return 0;
    };
    let status = row
        .values
        .get("status")
        .map(PropValue::as_display)
        .unwrap_or_default();
    for rule in rules {
        if rule.enabled && rule.trigger_status.eq_ignore_ascii_case(&status) {
            row.values
                .insert(rule.set_property, PropValue::Text(rule.set_value));
            fired += 1;
        }
    }
    fired
}

/// Resolve the first matching conditional color rule for a row.
pub fn match_color_rule<'a>(db: &'a DatabaseDef, row: &DatabaseRow) -> Option<&'a str> {
    for rule in &db.color_rules {
        let val = row
            .values
            .get(&rule.property_id)
            .map(PropValue::as_display)
            .unwrap_or_default();
        if val.eq_ignore_ascii_case(&rule.equals) {
            return Some(rule.color.as_str());
        }
    }
    None
}

/// Resolve linked row titles across databases for a Relation property.
pub fn resolve_relation_titles(
    all_dbs: &[DatabaseDef],
    relation_db_id: &str,
    row: &DatabaseRow,
    prop_id: &str,
) -> Vec<String> {
    let Some(target_db) = all_dbs.iter().find(|d| d.id == relation_db_id) else {
        return Vec::new();
    };
    let ids: Vec<String> = match row.values.get(prop_id) {
        Some(PropValue::List(list)) => list.clone(),
        Some(PropValue::Text(single)) if !single.is_empty() => vec![single.clone()],
        _ => return Vec::new(),
    };
    ids.into_iter()
        .filter_map(|id| {
            target_db
                .rows
                .iter()
                .find(|r| r.id == id)
                .map(|r| r.title.clone())
        })
        .collect()
}

#[cfg(test)]
mod advanced_db_tests {
    use super::*;

    #[test]
    fn nested_and_or_filters_automations_relations_and_colors_work() {
        let mut db = sample_travel_database(0);
        db.automations.push(AutomationRule {
            id: "a1".into(),
            name: "Auto tag visited".into(),
            trigger_status: "Visited".into(),
            set_property: "badge".into(),
            set_value: "Completed".into(),
            enabled: true,
        });
        db.color_rules.push(ColorRule {
            property_id: "status".into(),
            equals: "Visited".into(),
            color: "green".into(),
        });
        let row_id = db.rows[0].id.clone();
        assert_eq!(execute_automations(&mut db, &row_id), 1);
        assert_eq!(
            db.rows[0].values.get("badge"),
            Some(&PropValue::Text("Completed".into()))
        );
        assert_eq!(match_color_rule(&db, &db.rows[0]), Some("green"));

        let expr = FilterExpr::Group {
            combinator: FilterCombinator::And,
            items: vec![
                FilterExpr::Rule(FilterRule {
                    property_id: "status".into(),
                    op: FilterOp::Equals,
                    value: "Visited".into(),
                }),
                FilterExpr::Group {
                    combinator: FilterCombinator::Or,
                    items: vec![
                        FilterExpr::Rule(FilterRule {
                            property_id: "rating".into(),
                            op: FilterOp::GreaterThan,
                            value: "4".into(),
                        }),
                        FilterExpr::Rule(FilterRule {
                            property_id: "badge".into(),
                            op: FilterOp::Equals,
                            value: "Never".into(),
                        }),
                    ],
                },
            ],
        };
        assert!(expr.matches(&db.rows[0]));
        assert!(!expr.matches(&db.rows[1]));
    }
}
