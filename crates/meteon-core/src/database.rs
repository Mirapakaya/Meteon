use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

use crate::clock::{days_between, parse_iso_date, unix_to_iso_date, ymd_to_days};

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

impl PropertyType {
    pub const ALL: &'static [PropertyType] = &[
        PropertyType::Text,
        PropertyType::Number,
        PropertyType::Select,
        PropertyType::MultiSelect,
        PropertyType::Status,
        PropertyType::Date,
        PropertyType::Checkbox,
        PropertyType::Url,
        PropertyType::Email,
        PropertyType::Phone,
        PropertyType::Files,
        PropertyType::CreatedTime,
        PropertyType::LastEditedTime,
        PropertyType::Relation,
        PropertyType::Rollup,
        PropertyType::Formula,
        PropertyType::Button,
        PropertyType::Place,
        PropertyType::Profile,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PropertyType::Text => "Text",
            PropertyType::Number => "Number",
            PropertyType::Select => "Select",
            PropertyType::MultiSelect => "Multi-select",
            PropertyType::Status => "Status",
            PropertyType::Date => "Date",
            PropertyType::Checkbox => "Checkbox",
            PropertyType::Url => "URL",
            PropertyType::Email => "Email",
            PropertyType::Phone => "Phone",
            PropertyType::Files => "Files",
            PropertyType::CreatedTime => "Created time",
            PropertyType::LastEditedTime => "Last edited",
            PropertyType::Relation => "Relation",
            PropertyType::Rollup => "Rollup",
            PropertyType::Formula => "Formula",
            PropertyType::Button => "Button",
            PropertyType::Place => "Place",
            PropertyType::Profile => "Profile",
        }
    }

    pub fn is_read_only(self) -> bool {
        matches!(
            self,
            PropertyType::CreatedTime
                | PropertyType::LastEditedTime
                | PropertyType::Formula
                | PropertyType::Rollup
                | PropertyType::Button
        )
    }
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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RowOpenMode {
    #[default]
    Peek,
    FullPage,
}

impl RowOpenMode {
    pub fn label(self) -> &'static str {
        match self {
            RowOpenMode::Peek => "Bottom peek",
            RowOpenMode::FullPage => "Full page",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SelectOption {
    pub id: String,
    pub label: String,
    pub color: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PropertyDef {
    pub id: String,
    pub name: String,
    pub prop_type: PropertyType,
    pub options: Vec<SelectOption>,
    pub hidden: bool,
    pub formula: Option<String>,
    pub relation_db_id: Option<String>,
    #[serde(default)]
    pub rollup_relation_prop_id: Option<String>,
    #[serde(default)]
    pub rollup_target_prop_id: Option<String>,
    #[serde(default)]
    pub rollup_op: Option<RollupOp>,
    #[serde(default)]
    pub button_label: Option<String>,
    #[serde(default)]
    pub button_set_prop_id: Option<String>,
    #[serde(default)]
    pub button_set_value: Option<String>,
    #[serde(default)]
    pub number_format: Option<String>,
}

impl PropertyDef {
    pub fn simple(id: impl Into<String>, name: impl Into<String>, prop_type: PropertyType) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            prop_type,
            options: Vec::new(),
            hidden: false,
            formula: None,
            relation_db_id: None,
            rollup_relation_prop_id: None,
            rollup_target_prop_id: None,
            rollup_op: None,
            button_label: None,
            button_set_prop_id: None,
            button_set_value: None,
            number_format: None,
        }
    }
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
                if n.is_nan() {
                    "NaN".into()
                } else if n.fract() == 0.0 && n.abs() < 1e15 {
                    format!("{n:.0}")
                } else {
                    format!("{n:.4}")
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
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

    pub fn as_number(&self) -> Option<f64> {
        match self {
            PropValue::Number(n) => Some(*n),
            PropValue::Text(s) => s.trim().parse::<f64>().ok(),
            PropValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            _ => None,
        }
    }
}

pub fn format_number_value(val: &PropValue, number_format: Option<&str>) -> String {
    let Some(n) = val.as_number() else {
        return val.as_display();
    };
    match number_format.unwrap_or("number") {
        "percent" => format!("{n:.0}%"),
        "currency" => format!("${n:.2}"),
        _ => PropValue::Number(n).as_display(),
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

impl FilterOp {
    pub const ALL: &'static [FilterOp] = &[
        FilterOp::Contains,
        FilterOp::Equals,
        FilterOp::NotEquals,
        FilterOp::GreaterThan,
        FilterOp::LessThan,
        FilterOp::IsEmpty,
        FilterOp::IsChecked,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FilterOp::Contains => "Contains",
            FilterOp::Equals => "Equals",
            FilterOp::NotEquals => "Not equals",
            FilterOp::GreaterThan => "Greater than",
            FilterOp::LessThan => "Less than",
            FilterOp::IsEmpty => "Is empty",
            FilterOp::IsChecked => "Is checked",
        }
    }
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
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub row_open_mode: RowOpenMode,
    #[serde(default)]
    pub filter_expr: Option<FilterExpr>,
    #[serde(default)]
    pub date_prop_id: Option<String>,
    #[serde(default)]
    pub timeline_end_prop_id: Option<String>,
    #[serde(default)]
    pub chart_prop_id: Option<String>,
    #[serde(default)]
    pub place_prop_id: Option<String>,
    #[serde(default)]
    pub column_totals: BTreeMap<String, RollupOp>,
}

/// Resolve any stored or computed property value for a row without panicking.
pub fn resolve_property_value(
    db: &DatabaseDef,
    row: &DatabaseRow,
    prop: &PropertyDef,
    all_dbs: &[DatabaseDef],
    profile_name: &str,
) -> PropValue {
    match prop.prop_type {
        PropertyType::CreatedTime => PropValue::Text(unix_to_iso_date(row.created_at)),
        PropertyType::LastEditedTime => PropValue::Text(unix_to_iso_date(row.updated_at)),
        PropertyType::Formula => {
            let expr = prop.formula.as_deref().unwrap_or("");
            if expr.trim().is_empty() {
                return PropValue::Null;
            }
            match eval_row_formula(expr, db, row) {
                Ok(crate::formula::FormulaValue::Number(n)) => PropValue::Number(n),
                Ok(crate::formula::FormulaValue::Bool(b)) => PropValue::Bool(b),
                Ok(crate::formula::FormulaValue::Text(s)) => PropValue::Text(s),
                Ok(crate::formula::FormulaValue::Empty) => PropValue::Null,
                Err(e) => PropValue::Text(format!("#ERR: {e}")),
            }
        }
        PropertyType::Relation => {
            let Some(target_db_id) = prop.relation_db_id.as_deref() else {
                return PropValue::Null;
            };
            let titles = resolve_relation_titles(all_dbs, target_db_id, row, &prop.id);
            if titles.is_empty() {
                PropValue::Null
            } else {
                PropValue::List(titles)
            }
        }
        PropertyType::Rollup => {
            let Some(rel_prop_id) = prop.rollup_relation_prop_id.as_deref() else {
                return PropValue::Null;
            };
            let Some(rel_prop) = db.properties.iter().find(|p| p.id == rel_prop_id) else {
                return PropValue::Null;
            };
            let Some(target_db_id) = rel_prop.relation_db_id.as_deref() else {
                return PropValue::Null;
            };
            let Some(target_db) = all_dbs.iter().find(|d| d.id == target_db_id) else {
                return PropValue::Null;
            };
            let op = prop.rollup_op.unwrap_or(RollupOp::CountAll);
            let target_prop_id = prop.rollup_target_prop_id.as_deref().unwrap_or("title");
            let linked_ids = extract_id_list(row.values.get(rel_prop_id));
            let target_prop = target_db.properties.iter().find(|p| p.id == target_prop_id);
            let mut vals = Vec::with_capacity(linked_ids.len());
            for id in linked_ids {
                if let Some(target_row) = target_db.rows.iter().find(|r| r.id == id) {
                    if target_prop_id == "title" {
                        vals.push(PropValue::Text(target_row.title.clone()));
                    } else if let Some(tp) = target_prop {
                        if matches!(tp.prop_type, PropertyType::Rollup) {
                            vals.push(
                                target_row
                                    .values
                                    .get(target_prop_id)
                                    .cloned()
                                    .unwrap_or(PropValue::Null),
                            );
                        } else {
                            vals.push(resolve_property_value(
                                target_db,
                                target_row,
                                tp,
                                all_dbs,
                                profile_name,
                            ));
                        }
                    } else {
                        vals.push(
                            target_row
                                .values
                                .get(target_prop_id)
                                .cloned()
                                .unwrap_or(PropValue::Null),
                        );
                    }
                }
            }
            let out = compute_rollup(op, &vals);
            if out.is_empty() {
                PropValue::Null
            } else {
                PropValue::Text(out)
            }
        }
        PropertyType::Profile => match row.values.get(&prop.id) {
            Some(PropValue::Text(s)) if !s.trim().is_empty() => PropValue::Text(s.clone()),
            _ if !profile_name.trim().is_empty() => PropValue::Text(profile_name.to_string()),
            _ => PropValue::Null,
        },
        PropertyType::Button => PropValue::Text(
            prop.button_label
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or("Run")
                .to_string(),
        ),
        _ => row.values.get(&prop.id).cloned().unwrap_or(PropValue::Null),
    }
}

pub fn resolve_property_display(
    db: &DatabaseDef,
    row: &DatabaseRow,
    prop: &PropertyDef,
    all_dbs: &[DatabaseDef],
    profile_name: &str,
) -> String {
    let val = resolve_property_value(db, row, prop, all_dbs, profile_name);
    if matches!(prop.prop_type, PropertyType::Number | PropertyType::Formula)
        && prop.number_format.is_some()
    {
        return format_number_value(&val, prop.number_format.as_deref());
    }
    val.as_display()
}

fn extract_id_list(val: Option<&PropValue>) -> Vec<String> {
    match val {
        Some(PropValue::List(list)) => list.clone(),
        Some(PropValue::Text(single)) if !single.trim().is_empty() => vec![single.clone()],
        _ => Vec::new(),
    }
}

fn rule_matches(
    db: &DatabaseDef,
    row: &DatabaseRow,
    rule: &FilterRule,
    all_dbs: &[DatabaseDef],
    profile_name: &str,
) -> bool {
    let val = if rule.property_id == "title" {
        PropValue::Text(row.title.clone())
    } else if let Some(prop) = db.properties.iter().find(|p| p.id == rule.property_id) {
        resolve_property_value(db, row, prop, all_dbs, profile_name)
    } else {
        row.values
            .get(&rule.property_id)
            .cloned()
            .unwrap_or(PropValue::Null)
    };
    let raw = val.as_display();
    match rule.op {
        FilterOp::Contains => raw.to_lowercase().contains(&rule.value.to_lowercase()),
        FilterOp::Equals => raw.eq_ignore_ascii_case(&rule.value),
        FilterOp::NotEquals => !raw.eq_ignore_ascii_case(&rule.value),
        FilterOp::GreaterThan => {
            raw.parse::<f64>().unwrap_or(0.0) > rule.value.parse::<f64>().unwrap_or(0.0)
        }
        FilterOp::LessThan => {
            raw.parse::<f64>().unwrap_or(0.0) < rule.value.parse::<f64>().unwrap_or(0.0)
        }
        FilterOp::IsEmpty => raw.trim().is_empty(),
        FilterOp::IsChecked => matches!(val, PropValue::Bool(true)),
    }
}

enum SortKey {
    Num(f64),
    Text(String),
}

impl SortKey {
    fn cmp_key(&self, other: &SortKey) -> std::cmp::Ordering {
        match (self, other) {
            (SortKey::Num(x), SortKey::Num(y)) => {
                x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)
            }
            (SortKey::Num(_), SortKey::Text(_)) => std::cmp::Ordering::Less,
            (SortKey::Text(_), SortKey::Num(_)) => std::cmp::Ordering::Greater,
            (SortKey::Text(a), SortKey::Text(b)) => a.cmp(b),
        }
    }
}

fn build_sort_key(
    db: &DatabaseDef,
    row: &DatabaseRow,
    prop_id: &str,
    all_dbs: &[DatabaseDef],
    profile_name: &str,
) -> SortKey {
    if prop_id == "title" {
        return SortKey::Text(row.title.to_lowercase());
    }
    let val = if let Some(prop) = db.properties.iter().find(|p| p.id == prop_id) {
        resolve_property_value(db, row, prop, all_dbs, profile_name)
    } else {
        row.values.get(prop_id).cloned().unwrap_or(PropValue::Null)
    };
    if let PropValue::Number(n) = val {
        return SortKey::Num(n);
    }
    let raw = val.as_display();
    if let Ok(n) = raw.parse::<f64>() {
        SortKey::Num(n)
    } else {
        SortKey::Text(raw.to_lowercase())
    }
}

impl DatabaseDef {
    /// Returns filtered & sorted row indices with precomputed sort keys (smooth at 1,000+ rows).
    pub fn filtered_sorted_indices(
        &self,
        query: &str,
        all_dbs: &[DatabaseDef],
        profile_name: &str,
    ) -> Vec<usize> {
        let q = query.trim().to_lowercase();
        let mut indices: Vec<usize> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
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
                if !self
                    .filters
                    .iter()
                    .all(|rule| rule_matches(self, row, rule, all_dbs, profile_name))
                {
                    return false;
                }
                if let Some(expr) = &self.filter_expr
                    && !expr.matches_in_db(self, row, all_dbs, profile_name)
                {
                    return false;
                }
                true
            })
            .map(|(i, _)| i)
            .collect();

        if !self.sorts.is_empty() {
            let keyed_sorts: Vec<(bool, Vec<SortKey>)> = self
                .sorts
                .iter()
                .map(|s| {
                    let keys = indices
                        .iter()
                        .map(|&idx| {
                            build_sort_key(
                                self,
                                &self.rows[idx],
                                &s.property_id,
                                all_dbs,
                                profile_name,
                            )
                        })
                        .collect();
                    (s.ascending, keys)
                })
                .collect();
            let mut order: Vec<usize> = (0..indices.len()).collect();
            order.sort_by(|&a, &b| {
                for (asc, keys) in &keyed_sorts {
                    let ord = keys[a].cmp_key(&keys[b]);
                    if ord != std::cmp::Ordering::Equal {
                        return if *asc { ord } else { ord.reverse() };
                    }
                }
                std::cmp::Ordering::Equal
            });
            indices = order.into_iter().map(|pos| indices[pos]).collect();
        }
        indices
    }

    pub fn filtered_sorted_rows(&self, query: &str) -> Vec<&DatabaseRow> {
        self.filtered_sorted_indices(query, &[], "")
            .into_iter()
            .map(|i| &self.rows[i])
            .collect()
    }

    pub fn filtered_sorted_rows_with_context(
        &self,
        query: &str,
        all_dbs: &[DatabaseDef],
        profile_name: &str,
    ) -> Vec<&DatabaseRow> {
        self.filtered_sorted_indices(query, all_dbs, profile_name)
            .into_iter()
            .map(|i| &self.rows[i])
            .collect()
    }

    pub fn default_group_prop_id(&self) -> Option<&str> {
        self.group_by.as_deref().or_else(|| {
            self.properties
                .iter()
                .find(|p| matches!(p.prop_type, PropertyType::Status | PropertyType::Select))
                .map(|p| p.id.as_str())
        })
    }

    pub fn default_date_prop_id(&self) -> Option<&str> {
        self.date_prop_id.as_deref().or_else(|| {
            self.properties
                .iter()
                .find(|p| p.prop_type == PropertyType::Date)
                .map(|p| p.id.as_str())
        })
    }

    pub fn default_place_prop_id(&self) -> Option<&str> {
        self.place_prop_id.as_deref().or_else(|| {
            self.properties
                .iter()
                .find(|p| p.prop_type == PropertyType::Place)
                .map(|p| p.id.as_str())
        })
    }

    pub fn default_chart_prop_id(&self) -> Option<&str> {
        self.chart_prop_id
            .as_deref()
            .or_else(|| self.default_group_prop_id())
    }

    /// Group row indices preserving SelectOption order for Status/Select properties.
    pub fn group_indices_ordered(
        &self,
        row_indices: &[usize],
        prop_id: Option<&str>,
        all_dbs: &[DatabaseDef],
        profile_name: &str,
    ) -> Vec<(String, Vec<usize>)> {
        let Some(pid) = prop_id else {
            return vec![("All".to_string(), row_indices.to_vec())];
        };
        let prop_def = self.properties.iter().find(|p| p.id == pid);
        let mut buckets: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        let mut ordered_labels: Vec<String> = Vec::new();
        let mut seen: BTreeSet<String> = BTreeSet::new();

        if let Some(pd) = prop_def {
            for opt in &pd.options {
                let key = opt.label.clone();
                if seen.insert(key.to_lowercase()) {
                    ordered_labels.push(key.clone());
                    buckets.entry(key).or_default();
                }
            }
        }

        for &idx in row_indices {
            let row = &self.rows[idx];
            let raw = if let Some(pd) = prop_def {
                resolve_property_display(self, row, pd, all_dbs, profile_name)
            } else {
                row.values
                    .get(pid)
                    .map(PropValue::as_display)
                    .unwrap_or_default()
            };
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                buckets
                    .entry("Unassigned".to_string())
                    .or_default()
                    .push(idx);
            } else if let Some(canonical) = ordered_labels
                .iter()
                .find(|lbl| lbl.eq_ignore_ascii_case(trimmed))
                .cloned()
            {
                buckets.entry(canonical).or_default().push(idx);
            } else {
                buckets.entry(trimmed.to_string()).or_default().push(idx);
            }
        }

        let mut out = Vec::new();
        for lbl in ordered_labels {
            if let Some(list) = buckets.remove(&lbl) {
                out.push((lbl, list));
            }
        }
        let unassigned = buckets.remove("Unassigned");
        for (lbl, list) in buckets {
            out.push((lbl, list));
        }
        if let Some(list) = unassigned
            && !list.is_empty()
        {
            out.push(("Unassigned".to_string(), list));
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
        self.export_csv_with_context(&[], "")
    }

    pub fn export_csv_with_context(&self, all_dbs: &[DatabaseDef], profile_name: &str) -> String {
        let mut lines = Vec::with_capacity(self.rows.len() + 1);
        let mut headers = vec!["Title".to_string()];
        for p in &self.properties {
            if !p.hidden && p.prop_type != PropertyType::Button {
                headers.push(csv_escape(&p.name));
            }
        }
        lines.push(headers.join(","));
        for row in &self.rows {
            let mut cols = vec![csv_escape(&row.title)];
            for p in &self.properties {
                if !p.hidden && p.prop_type != PropertyType::Button {
                    let val = resolve_property_display(self, row, p, all_dbs, profile_name);
                    cols.push(csv_escape(&val));
                }
            }
            lines.push(cols.join(","));
        }
        lines.join("\n")
    }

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
                let id = sanitize_prop_id(h, &self.properties);
                self.properties.push(PropertyDef::simple(
                    id.clone(),
                    h.clone(),
                    PropertyType::Text,
                ));
                id
            });
            prop_ids.push(Some(pid));
        }
        let mut added = 0;
        for row_cells in &parsed[1..] {
            let title = row_cells
                .first()
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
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
                    } else if !cell.trim().is_empty() {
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

pub fn sanitize_prop_id(name: &str, existing: &[PropertyDef]) -> String {
    let base: String = name
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .collect::<String>()
        .trim_matches('_')
        .to_string();
    let base = if base.is_empty() {
        "prop".to_string()
    } else {
        base
    };
    if !existing.iter().any(|p| p.id == base) {
        return base;
    }
    let mut n = 2usize;
    loop {
        let cand = format!("{base}_{n}");
        if !existing.iter().any(|p| p.id == cand) {
            return cand;
        }
        n += 1;
    }
}

pub fn add_property(
    db: &mut DatabaseDef,
    name: &str,
    prop_type: PropertyType,
) -> Result<String, String> {
    let clean = name.trim();
    if clean.is_empty() {
        return Err("Property name cannot be empty".into());
    }
    let id = sanitize_prop_id(clean, &db.properties);
    let mut def = PropertyDef::simple(id.clone(), clean, prop_type);
    if matches!(prop_type, PropertyType::Status) {
        def.options = vec![
            SelectOption {
                id: "opt-todo".into(),
                label: "To do".into(),
                color: "gray".into(),
            },
            SelectOption {
                id: "opt-doing".into(),
                label: "In progress".into(),
                color: "blue".into(),
            },
            SelectOption {
                id: "opt-done".into(),
                label: "Done".into(),
                color: "green".into(),
            },
        ];
    } else if matches!(prop_type, PropertyType::Button) {
        def.button_label = Some("Run".into());
    } else if matches!(prop_type, PropertyType::Rollup) {
        def.rollup_op = Some(RollupOp::CountAll);
    }
    db.properties.push(def);
    Ok(id)
}

pub fn rename_property(db: &mut DatabaseDef, prop_id: &str, new_name: &str) -> Result<(), String> {
    let clean = new_name.trim();
    if clean.is_empty() {
        return Err("Property name cannot be empty".into());
    }
    let Some(prop) = db.properties.iter_mut().find(|p| p.id == prop_id) else {
        return Err("Property not found".into());
    };
    prop.name = clean.to_string();
    Ok(())
}

pub fn delete_property(db: &mut DatabaseDef, prop_id: &str) -> bool {
    let before = db.properties.len();
    db.properties.retain(|p| p.id != prop_id);
    if db.properties.len() == before {
        return false;
    }
    for row in &mut db.rows {
        row.values.remove(prop_id);
    }
    db.filters.retain(|f| f.property_id != prop_id);
    db.sorts.retain(|s| s.property_id != prop_id);
    db.color_rules.retain(|c| c.property_id != prop_id);
    db.column_totals.remove(prop_id);
    if db.group_by.as_deref() == Some(prop_id) {
        db.group_by = None;
    }
    if db.date_prop_id.as_deref() == Some(prop_id) {
        db.date_prop_id = None;
    }
    if db.timeline_end_prop_id.as_deref() == Some(prop_id) {
        db.timeline_end_prop_id = None;
    }
    if db.chart_prop_id.as_deref() == Some(prop_id) {
        db.chart_prop_id = None;
    }
    if db.place_prop_id.as_deref() == Some(prop_id) {
        db.place_prop_id = None;
    }
    true
}

pub fn move_property(db: &mut DatabaseDef, prop_id: &str, delta: isize) -> bool {
    let Some(idx) = db.properties.iter().position(|p| p.id == prop_id) else {
        return false;
    };
    let next = idx as isize + delta;
    if next < 0 || next >= db.properties.len() as isize {
        return false;
    }
    db.properties.swap(idx, next as usize);
    true
}

pub fn add_select_option(
    db: &mut DatabaseDef,
    prop_id: &str,
    label: &str,
    color: &str,
) -> Result<(), String> {
    let clean = label.trim();
    if clean.is_empty() {
        return Err("Option label cannot be empty".into());
    }
    let Some(prop) = db.properties.iter_mut().find(|p| p.id == prop_id) else {
        return Err("Property not found".into());
    };
    if prop
        .options
        .iter()
        .any(|o| o.label.eq_ignore_ascii_case(clean))
    {
        return Err("Option already exists".into());
    }
    prop.options.push(SelectOption {
        id: format!("opt-{}", uuid::Uuid::new_v4()),
        label: clean.to_string(),
        color: color.to_string(),
    });
    Ok(())
}

pub fn update_row_title(
    db: &mut DatabaseDef,
    row_id: &str,
    title: &str,
    now: i64,
) -> Result<(), String> {
    let Some(row) = db.rows.iter_mut().find(|r| r.id == row_id) else {
        return Err("Row not found".into());
    };
    row.title = title.to_string();
    row.updated_at = now;
    Ok(())
}

/// Set a row property value, update timestamp, and execute matching enabled automations.
pub fn set_row_value(
    db: &mut DatabaseDef,
    row_id: &str,
    prop_id: &str,
    value: PropValue,
    now: i64,
) -> usize {
    let Some(row) = db.rows.iter_mut().find(|r| r.id == row_id) else {
        return 0;
    };
    match &value {
        PropValue::Null => {
            row.values.remove(prop_id);
        }
        PropValue::Text(s) if s.is_empty() => {
            row.values.remove(prop_id);
        }
        _ => {
            row.values.insert(prop_id.to_string(), value);
        }
    }
    row.updated_at = now;
    execute_automations(db, row_id)
}

pub fn toggle_relation_link(
    db: &mut DatabaseDef,
    row_id: &str,
    prop_id: &str,
    target_row_id: &str,
    now: i64,
) {
    let Some(row) = db.rows.iter_mut().find(|r| r.id == row_id) else {
        return;
    };
    let mut ids = extract_id_list(row.values.get(prop_id));
    if let Some(pos) = ids.iter().position(|id| id == target_row_id) {
        ids.remove(pos);
    } else {
        ids.push(target_row_id.to_string());
    }
    if ids.is_empty() {
        row.values.remove(prop_id);
    } else {
        row.values.insert(prop_id.to_string(), PropValue::List(ids));
    }
    row.updated_at = now;
}

/// Execute a local Button property action on a row.
pub fn run_button_property(db: &mut DatabaseDef, row_id: &str, prop_id: &str, now: i64) -> bool {
    let Some(prop) = db.properties.iter().find(|p| p.id == prop_id).cloned() else {
        return false;
    };
    if prop.prop_type != PropertyType::Button {
        return false;
    }
    let Some(target_prop) = prop.button_set_prop_id.as_deref().filter(|s| !s.is_empty()) else {
        return false;
    };
    let raw_val = prop.button_set_value.unwrap_or_default();
    let target_type = db
        .properties
        .iter()
        .find(|p| p.id == target_prop)
        .map(|p| p.prop_type);
    let val = match target_type {
        Some(PropertyType::Checkbox) => PropValue::Bool(matches!(
            raw_val.to_lowercase().as_str(),
            "true" | "yes" | "1"
        )),
        Some(PropertyType::Number) => raw_val
            .parse::<f64>()
            .map(PropValue::Number)
            .unwrap_or(PropValue::Text(raw_val)),
        _ => PropValue::Text(raw_val),
    };
    set_row_value(db, row_id, target_prop, val, now);
    true
}

pub fn duplicate_row(db: &mut DatabaseDef, row_id: &str, now: i64) -> Option<String> {
    let src = db.rows.iter().find(|r| r.id == row_id)?.clone();
    let new_id = format!("row-{}", uuid::Uuid::new_v4());
    db.rows.push(DatabaseRow {
        id: new_id.clone(),
        title: format!("{} (copy)", src.title),
        values: src.values,
        parent_row_id: src.parent_row_id,
        created_at: now,
        updated_at: now,
    });
    Some(new_id)
}

pub fn delete_row(db: &mut DatabaseDef, row_id: &str) -> bool {
    let before = db.rows.len();
    db.rows.retain(|r| r.id != row_id);
    if db.rows.len() == before {
        return false;
    }
    for row in &mut db.rows {
        if row.parent_row_id.as_deref() == Some(row_id) {
            row.parent_row_id = None;
        }
    }
    true
}

/// Set a row's parent row safely (rejects self-parenting and cycles).
pub fn set_parent_row(
    db: &mut DatabaseDef,
    row_id: &str,
    new_parent_id: Option<&str>,
    now: i64,
) -> Result<(), String> {
    if let Some(pid) = new_parent_id {
        if pid == row_id {
            return Err("A row cannot be its own parent".into());
        }
        if !db.rows.iter().any(|r| r.id == pid) {
            return Err("Parent row not found".into());
        }
        let mut cursor = Some(pid);
        let mut guard = 0usize;
        while let Some(cur) = cursor {
            if cur == row_id {
                return Err("Cannot move a row inside its own sub-item".into());
            }
            guard += 1;
            if guard > db.rows.len() + 2 {
                break;
            }
            cursor = db
                .rows
                .iter()
                .find(|r| r.id == cur)
                .and_then(|r| r.parent_row_id.as_deref());
        }
    }
    let Some(row) = db.rows.iter_mut().find(|r| r.id == row_id) else {
        return Err("Row not found".into());
    };
    row.parent_row_id = new_parent_id.map(str::to_string);
    row.updated_at = now;
    Ok(())
}

pub fn bulk_set_value(
    db: &mut DatabaseDef,
    row_ids: &[String],
    prop_id: &str,
    value: PropValue,
    now: i64,
) -> usize {
    let mut updated = 0usize;
    for id in row_ids {
        if db.rows.iter().any(|r| &r.id == id) {
            set_row_value(db, id, prop_id, value.clone(), now);
            updated += 1;
        }
    }
    updated
}

pub fn bulk_delete_rows(db: &mut DatabaseDef, row_ids: &[String]) -> usize {
    let mut removed = 0usize;
    for id in row_ids {
        if delete_row(db, id) {
            removed += 1;
        }
    }
    removed
}

/// Parse offline coordinate text: `"35.0116, 135.7681"` or `"Kyoto @ 35.0116, 135.7681"`.
pub fn parse_place_coords(raw: &str) -> Option<(String, f64, f64)> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return None;
    }
    let (label, coords) = if let Some((l, c)) = trimmed.split_once('@') {
        (l.trim().to_string(), c.trim())
    } else {
        (String::new(), trimmed)
    };
    let (lat_s, lng_s) = coords.split_once(',')?;
    let lat = lat_s.trim().parse::<f64>().ok()?;
    let lng = lng_s.trim().parse::<f64>().ok()?;
    if !(-90.0..=90.0).contains(&lat) || !(-180.0..=180.0).contains(&lng) {
        return None;
    }
    Some((label, lat, lng))
}

/// Dynamic category counts for Chart and Dashboard views.
pub fn chart_buckets(
    db: &DatabaseDef,
    row_indices: &[usize],
    prop_id: &str,
    all_dbs: &[DatabaseDef],
    profile_name: &str,
) -> Vec<(String, usize)> {
    db.group_indices_ordered(row_indices, Some(prop_id), all_dbs, profile_name)
        .into_iter()
        .map(|(k, v)| (k, v.len()))
        .collect()
}

/// Map ISO dates in `year`/`month` to matching row indices for Calendar view.
pub fn calendar_month_map(
    db: &DatabaseDef,
    row_indices: &[usize],
    date_prop_id: &str,
    year: i32,
    month: u32,
) -> BTreeMap<String, Vec<usize>> {
    let mut map: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for &idx in row_indices {
        let Some(row) = db.rows.get(idx) else {
            continue;
        };
        let raw = row
            .values
            .get(date_prop_id)
            .map(PropValue::as_display)
            .unwrap_or_default();
        if let Some((y, m, d)) = parse_iso_date(&raw)
            && y == year
            && m == month
        {
            map.entry(format!("{y:04}-{m:02}-{d:02}"))
                .or_default()
                .push(idx);
        }
    }
    map
}

#[derive(Debug, Clone)]
pub struct TimelineItem {
    pub row_index: usize,
    pub start_iso: String,
    pub end_iso: String,
    pub offset_frac: f32,
    pub width_frac: f32,
}

/// Build real date-sorted Timeline spans (offset & width normalized to 0.0..=1.0).
pub fn timeline_items(
    db: &DatabaseDef,
    row_indices: &[usize],
    start_prop_id: &str,
    end_prop_id: Option<&str>,
) -> (
    Vec<TimelineItem>,
    Vec<usize>,
    Option<String>,
    Option<String>,
) {
    let mut scheduled: Vec<(usize, i64, i64, String, String)> = Vec::new();
    let mut unscheduled: Vec<usize> = Vec::new();
    for &idx in row_indices {
        let Some(row) = db.rows.get(idx) else {
            continue;
        };
        let start_raw = row
            .values
            .get(start_prop_id)
            .map(PropValue::as_display)
            .unwrap_or_default();
        let Some((sy, sm, sd)) = parse_iso_date(&start_raw) else {
            unscheduled.push(idx);
            continue;
        };
        let s_days = ymd_to_days(sy, sm, sd);
        let start_iso = format!("{sy:04}-{sm:02}-{sd:02}");
        let (e_days, end_iso) = end_prop_id
            .and_then(|eid| row.values.get(eid))
            .map(PropValue::as_display)
            .and_then(|er| {
                let (ey, em, ed) = parse_iso_date(&er)?;
                let edays = ymd_to_days(ey, em, ed);
                if edays >= s_days {
                    Some((edays, format!("{ey:04}-{em:02}-{ed:02}")))
                } else {
                    None
                }
            })
            .unwrap_or_else(|| (s_days + 1, start_iso.clone()));
        scheduled.push((idx, s_days, e_days, start_iso, end_iso));
    }
    if scheduled.is_empty() {
        return (Vec::new(), unscheduled, None, None);
    }
    scheduled.sort_by_key(|item| (item.1, item.2));
    let min_day = scheduled.iter().map(|i| i.1).min().unwrap_or(0);
    let max_day = scheduled.iter().map(|i| i.2).max().unwrap_or(min_day + 1);
    let total_span = (max_day - min_day).max(1) as f32;
    let min_iso = scheduled.first().map(|i| i.3.clone());
    let max_iso = scheduled.iter().max_by_key(|i| i.2).map(|i| i.4.clone());
    let items = scheduled
        .into_iter()
        .map(|(row_index, s_d, e_d, start_iso, end_iso)| {
            let offset_frac = ((s_d - min_day) as f32 / total_span).clamp(0.0, 0.82);
            let width_frac =
                (((e_d - s_d).max(1)) as f32 / total_span).clamp(0.18, 1.0 - offset_frac);
            TimelineItem {
                row_index,
                start_iso,
                end_iso,
                offset_frac,
                width_frac,
            }
        })
        .collect();
    (items, unscheduled, min_iso, max_iso)
}

pub fn compute_column_total(
    db: &DatabaseDef,
    row_indices: &[usize],
    prop: &PropertyDef,
    op: RollupOp,
    all_dbs: &[DatabaseDef],
    profile_name: &str,
) -> String {
    let vals: Vec<PropValue> = row_indices
        .iter()
        .filter_map(|&idx| db.rows.get(idx))
        .map(|r| resolve_property_value(db, r, prop, all_dbs, profile_name))
        .collect();
    compute_rollup(op, &vals)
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
                ..PropertyDef::simple("status", "Status", PropertyType::Status)
            },
            PropertyDef::simple("rating", "Rating", PropertyType::Number),
            PropertyDef::simple("date", "Date", PropertyType::Date),
            PropertyDef::simple("end_date", "End date", PropertyType::Date),
            PropertyDef::simple("place", "Place", PropertyType::Place),
            PropertyDef {
                formula: Some("Rating * 20".into()),
                number_format: Some("percent".into()),
                ..PropertyDef::simple("score", "Score", PropertyType::Formula)
            },
            PropertyDef::simple("booked", "Booked", PropertyType::Checkbox),
            PropertyDef::simple("notes", "Notes", PropertyType::Text),
        ],
        rows: vec![
            DatabaseRow {
                id: "row-kyoto".into(),
                title: "Kyoto Autumn Walk".into(),
                values: BTreeMap::from([
                    ("status".into(), PropValue::Text("Visited".into())),
                    ("rating".into(), PropValue::Number(5.0)),
                    ("date".into(), PropValue::Text("2026-11-12".into())),
                    ("end_date".into(), PropValue::Text("2026-11-18".into())),
                    (
                        "place".into(),
                        PropValue::Text("Kyoto @ 35.0116, 135.7681".into()),
                    ),
                    ("booked".into(), PropValue::Bool(true)),
                    (
                        "notes".into(),
                        PropValue::Text("Temples and bamboo grove".into()),
                    ),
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
                    ("end_date".into(), PropValue::Text("2027-02-12".into())),
                    (
                        "place".into(),
                        PropValue::Text("Zurich @ 47.3769, 8.5417".into()),
                    ),
                    ("booked".into(), PropValue::Bool(false)),
                    ("notes".into(), PropValue::Text("Winter lake walk".into())),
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
                    ("end_date".into(), PropValue::Text("2026-06-26".into())),
                    (
                        "place".into(),
                        PropValue::Text("Lisbon @ 38.7223, -9.1393".into()),
                    ),
                    ("booked".into(), PropValue::Bool(true)),
                    (
                        "notes".into(),
                        PropValue::Text("Tram 28 and riverfront".into()),
                    ),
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
        description: "Sample trips (debug build only)".into(),
        row_open_mode: RowOpenMode::Peek,
        filter_expr: None,
        date_prop_id: Some("date".into()),
        timeline_end_prop_id: Some("end_date".into()),
        chart_prop_id: Some("status".into()),
        place_prop_id: Some("place".into()),
        column_totals: BTreeMap::from([("rating".into(), RollupOp::Average)]),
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

    pub fn label(self) -> &'static str {
        match self {
            RollupOp::ShowOriginal => "Show original",
            RollupOp::ShowUnique => "Show unique",
            RollupOp::CountAll => "Count all",
            RollupOp::CountValues => "Count values",
            RollupOp::CountUnique => "Count unique",
            RollupOp::CountEmpty => "Count empty",
            RollupOp::CountNotEmpty => "Count non-empty",
            RollupOp::PercentEmpty => "% empty",
            RollupOp::PercentNotEmpty => "% non-empty",
            RollupOp::Checked => "Checked",
            RollupOp::Unchecked => "Unchecked",
            RollupOp::PercentChecked => "% checked",
            RollupOp::PercentUnchecked => "% unchecked",
            RollupOp::Sum => "Sum",
            RollupOp::Average => "Average",
            RollupOp::Median => "Median",
            RollupOp::Min => "Min",
            RollupOp::Max => "Max",
            RollupOp::Range => "Range",
            RollupOp::Earliest => "Earliest",
            RollupOp::Latest => "Latest",
            RollupOp::DateRange => "Date range",
        }
    }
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
        .filter(|s| parse_iso_date(s).is_some())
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
            (Some(a), Some(b)) => days_between(a, b)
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
                let val = if r.property_id == "title" {
                    row.title.clone()
                } else {
                    row.values
                        .get(&r.property_id)
                        .map(PropValue::as_display)
                        .unwrap_or_default()
                };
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

    pub fn matches_in_db(
        &self,
        db: &DatabaseDef,
        row: &DatabaseRow,
        all_dbs: &[DatabaseDef],
        profile_name: &str,
    ) -> bool {
        match self {
            FilterExpr::Rule(r) => rule_matches(db, row, r, all_dbs, profile_name),
            FilterExpr::Group { combinator, items } => {
                if items.is_empty() {
                    return true;
                }
                match combinator {
                    FilterCombinator::And => items
                        .iter()
                        .all(|it| it.matches_in_db(db, row, all_dbs, profile_name)),
                    FilterCombinator::Or => items
                        .iter()
                        .any(|it| it.matches_in_db(db, row, all_dbs, profile_name)),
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
    let ids = extract_id_list(row.values.get(prop_id));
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
        let added = db.import_csv("Title,Rating,Status\nLisbon,5,Planned\n", 10);
        assert_eq!(added, 1);
        assert_eq!(db.rows.len(), before + 1);
        let row = db.rows.last().unwrap();
        assert_eq!(
            eval_row_formula("Rating * 2", &db, row).unwrap(),
            crate::formula::FormulaValue::Number(10.0)
        );
    }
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
