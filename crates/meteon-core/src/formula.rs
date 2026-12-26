use std::collections::BTreeMap;

use crate::clock::{days_between, now_unix, shift_iso_days, today_iso, unix_to_iso_date};

#[derive(Debug, Clone, PartialEq)]
pub enum FormulaValue {
    Number(f64),
    Text(String),
    Bool(bool),
    Empty,
}

impl FormulaValue {
    pub fn as_display(&self) -> String {
        match self {
            FormulaValue::Number(n) => {
                if n.is_nan() {
                    "NaN".into()
                } else if n.fract() == 0.0 && n.abs() < 1e15 {
                    format!("{n:.0}")
                } else {
                    format!("{:.4}", n)
                        .trim_end_matches('0')
                        .trim_end_matches('.')
                        .to_string()
                }
            }
            FormulaValue::Text(s) => s.clone(),
            FormulaValue::Bool(b) => {
                if *b {
                    "true".into()
                } else {
                    "false".into()
                }
            }
            FormulaValue::Empty => String::new(),
        }
    }

    pub fn is_truthy(&self) -> bool {
        match self {
            FormulaValue::Bool(b) => *b,
            FormulaValue::Number(n) => *n != 0.0 && !n.is_nan(),
            FormulaValue::Text(s) => !s.is_empty(),
            FormulaValue::Empty => false,
        }
    }

    pub fn as_number(&self) -> Option<f64> {
        match self {
            FormulaValue::Number(n) => Some(*n),
            FormulaValue::Bool(b) => Some(if *b { 1.0 } else { 0.0 }),
            FormulaValue::Text(s) => s.trim().parse::<f64>().ok(),
            FormulaValue::Empty => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
enum Tok {
    Num(f64),
    Str(String),
    Ident(String),
    Plus,
    Minus,
    Star,
    Slash,
    Percent,
    EqEq,
    NotEq,
    Lt,
    LtEq,
    Gt,
    GtEq,
    And,
    Or,
    Bang,
    Question,
    Colon,
    LParen,
    RParen,
    Comma,
    Eof,
}

fn tokenize(input: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || (c == '.' && i + 1 < chars.len() && chars[i + 1].is_ascii_digit())
        {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let s: String = chars[start..i].iter().collect();
            let n = s
                .parse::<f64>()
                .map_err(|_| format!("Invalid number '{s}'"))?;
            out.push(Tok::Num(n));
            continue;
        }
        if c == '"' || c == '\'' {
            let quote = c;
            i += 1;
            let mut s = String::new();
            let mut closed = false;
            while i < chars.len() {
                if chars[i] == '\\' && i + 1 < chars.len() {
                    i += 1;
                    s.push(match chars[i] {
                        'n' => '\n',
                        't' => '\t',
                        other => other,
                    });
                } else if chars[i] == quote {
                    i += 1;
                    closed = true;
                    break;
                } else {
                    s.push(chars[i]);
                }
                i += 1;
            }
            if !closed {
                return Err("Unterminated string literal".into());
            }
            out.push(Tok::Str(s));
            continue;
        }
        if c.is_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let ident: String = chars[start..i].iter().collect();
            match ident.as_str() {
                "and" | "AND" => out.push(Tok::And),
                "or" | "OR" => out.push(Tok::Or),
                "not" | "NOT" => out.push(Tok::Bang),
                _ => out.push(Tok::Ident(ident)),
            }
            continue;
        }
        let next = chars.get(i + 1).copied();
        match (c, next) {
            ('=', Some('=')) => {
                out.push(Tok::EqEq);
                i += 2;
            }
            ('!', Some('=')) => {
                out.push(Tok::NotEq);
                i += 2;
            }
            ('<', Some('=')) => {
                out.push(Tok::LtEq);
                i += 2;
            }
            ('>', Some('=')) => {
                out.push(Tok::GtEq);
                i += 2;
            }
            ('&', Some('&')) => {
                out.push(Tok::And);
                i += 2;
            }
            ('|', Some('|')) => {
                out.push(Tok::Or);
                i += 2;
            }
            ('+', _) => {
                out.push(Tok::Plus);
                i += 1;
            }
            ('-', _) => {
                out.push(Tok::Minus);
                i += 1;
            }
            ('*', _) => {
                out.push(Tok::Star);
                i += 1;
            }
            ('/', _) => {
                out.push(Tok::Slash);
                i += 1;
            }
            ('%', _) => {
                out.push(Tok::Percent);
                i += 1;
            }
            ('<', _) => {
                out.push(Tok::Lt);
                i += 1;
            }
            ('>', _) => {
                out.push(Tok::Gt);
                i += 1;
            }
            ('!', _) => {
                out.push(Tok::Bang);
                i += 1;
            }
            ('?', _) => {
                out.push(Tok::Question);
                i += 1;
            }
            (':', _) => {
                out.push(Tok::Colon);
                i += 1;
            }
            ('(', _) => {
                out.push(Tok::LParen);
                i += 1;
            }
            (')', _) => {
                out.push(Tok::RParen);
                i += 1;
            }
            (',', _) => {
                out.push(Tok::Comma);
                i += 1;
            }
            _ => return Err(format!("Unexpected character '{c}'")),
        }
    }
    out.push(Tok::Eof);
    Ok(out)
}

struct Parser<'a> {
    toks: Vec<Tok>,
    pos: usize,
    props: &'a BTreeMap<String, FormulaValue>,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> &Tok {
        self.toks.get(self.pos).unwrap_or(&Tok::Eof)
    }

    fn bump(&mut self) -> Tok {
        let t = self.peek().clone();
        self.pos += 1;
        t
    }

    fn parse_ternary(&mut self) -> Result<FormulaValue, String> {
        let cond = self.parse_or()?;
        if matches!(self.peek(), Tok::Question) {
            self.bump();
            let t_branch = self.parse_ternary()?;
            if !matches!(self.bump(), Tok::Colon) {
                return Err("Expected ':' in ternary expression".into());
            }
            let f_branch = self.parse_ternary()?;
            Ok(if cond.is_truthy() { t_branch } else { f_branch })
        } else {
            Ok(cond)
        }
    }

    fn parse_or(&mut self) -> Result<FormulaValue, String> {
        let mut lhs = self.parse_and()?;
        while matches!(self.peek(), Tok::Or) {
            self.bump();
            let rhs = self.parse_and()?;
            lhs = FormulaValue::Bool(lhs.is_truthy() || rhs.is_truthy());
        }
        Ok(lhs)
    }

    fn parse_and(&mut self) -> Result<FormulaValue, String> {
        let mut lhs = self.parse_cmp()?;
        while matches!(self.peek(), Tok::And) {
            self.bump();
            let rhs = self.parse_cmp()?;
            lhs = FormulaValue::Bool(lhs.is_truthy() && rhs.is_truthy());
        }
        Ok(lhs)
    }

    fn parse_cmp(&mut self) -> Result<FormulaValue, String> {
        let mut lhs = self.parse_add()?;
        while matches!(
            self.peek(),
            Tok::EqEq | Tok::NotEq | Tok::Lt | Tok::LtEq | Tok::Gt | Tok::GtEq
        ) {
            let op = self.bump();
            let rhs = self.parse_add()?;
            let res = match (&lhs, &rhs, op) {
                (a, b, Tok::EqEq) => match (a.as_number(), b.as_number()) {
                    (Some(x), Some(y)) => (x - y).abs() < 1e-9,
                    _ => a.as_display() == b.as_display(),
                },
                (a, b, Tok::NotEq) => match (a.as_number(), b.as_number()) {
                    (Some(x), Some(y)) => (x - y).abs() >= 1e-9,
                    _ => a.as_display() != b.as_display(),
                },
                (a, b, Tok::Lt) => cmp_vals(a, b)? < 0,
                (a, b, Tok::LtEq) => cmp_vals(a, b)? <= 0,
                (a, b, Tok::Gt) => cmp_vals(a, b)? > 0,
                (a, b, Tok::GtEq) => cmp_vals(a, b)? >= 0,
                _ => false,
            };
            lhs = FormulaValue::Bool(res);
        }
        Ok(lhs)
    }

    fn parse_add(&mut self) -> Result<FormulaValue, String> {
        let mut lhs = self.parse_mul()?;
        loop {
            match self.peek() {
                Tok::Plus => {
                    self.bump();
                    let rhs = self.parse_mul()?;
                    lhs = match (&lhs, &rhs) {
                        (FormulaValue::Text(a), b) => {
                            FormulaValue::Text(format!("{a}{}", b.as_display()))
                        }
                        (a, FormulaValue::Text(b)) => {
                            FormulaValue::Text(format!("{}{b}", a.as_display()))
                        }
                        _ => FormulaValue::Number(
                            lhs.as_number().unwrap_or(0.0) + rhs.as_number().unwrap_or(0.0),
                        ),
                    };
                }
                Tok::Minus => {
                    self.bump();
                    let rhs = self.parse_mul()?;
                    lhs = FormulaValue::Number(
                        lhs.as_number().unwrap_or(0.0) - rhs.as_number().unwrap_or(0.0),
                    );
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_mul(&mut self) -> Result<FormulaValue, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Tok::Star => {
                    self.bump();
                    let rhs = self.parse_unary()?;
                    lhs = FormulaValue::Number(
                        lhs.as_number().unwrap_or(0.0) * rhs.as_number().unwrap_or(0.0),
                    );
                }
                Tok::Slash => {
                    self.bump();
                    let rhs = self.parse_unary()?;
                    let d = rhs.as_number().unwrap_or(0.0);
                    if d == 0.0 {
                        return Err("Division by zero".into());
                    }
                    lhs = FormulaValue::Number(lhs.as_number().unwrap_or(0.0) / d);
                }
                Tok::Percent => {
                    self.bump();
                    let rhs = self.parse_unary()?;
                    let d = rhs.as_number().unwrap_or(0.0);
                    if d == 0.0 {
                        return Err("Modulo by zero".into());
                    }
                    lhs = FormulaValue::Number(lhs.as_number().unwrap_or(0.0) % d);
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<FormulaValue, String> {
        match self.peek() {
            Tok::Minus => {
                self.bump();
                Ok(FormulaValue::Number(
                    -self.parse_unary()?.as_number().unwrap_or(0.0),
                ))
            }
            Tok::Bang => {
                self.bump();
                Ok(FormulaValue::Bool(!self.parse_unary()?.is_truthy()))
            }
            _ => self.parse_primary(),
        }
    }

    fn parse_args(&mut self) -> Result<Vec<FormulaValue>, String> {
        let mut args = Vec::new();
        if matches!(self.peek(), Tok::RParen) {
            self.bump();
            return Ok(args);
        }
        loop {
            args.push(self.parse_ternary()?);
            match self.bump() {
                Tok::Comma => continue,
                Tok::RParen => break,
                _ => return Err("Expected ',' or ')' in argument list".into()),
            }
        }
        Ok(args)
    }

    fn parse_primary(&mut self) -> Result<FormulaValue, String> {
        match self.bump() {
            Tok::Num(n) => Ok(FormulaValue::Number(n)),
            Tok::Str(s) => Ok(FormulaValue::Text(s)),
            Tok::LParen => {
                let v = self.parse_ternary()?;
                if !matches!(self.bump(), Tok::RParen) {
                    return Err("Expected ')'".into());
                }
                Ok(v)
            }
            Tok::Ident(name) => {
                if matches!(self.peek(), Tok::LParen) {
                    self.bump();
                    let args = self.parse_args()?;
                    self.call_fn(&name, &args)
                } else {
                    match name.as_str() {
                        "true" => Ok(FormulaValue::Bool(true)),
                        "false" => Ok(FormulaValue::Bool(false)),
                        "empty" => Ok(FormulaValue::Empty),
                        _ => Ok(self
                            .props
                            .get(&name)
                            .cloned()
                            .unwrap_or(FormulaValue::Empty)),
                    }
                }
            }
            other => Err(format!("Unexpected token: {other:?}")),
        }
    }

    fn call_fn(&self, name: &str, args: &[FormulaValue]) -> Result<FormulaValue, String> {
        let arg = |i: usize| args.get(i).cloned().unwrap_or(FormulaValue::Empty);
        match name.to_ascii_lowercase().as_str() {
            "prop" => {
                let key = arg(0).as_display();
                Ok(self.props.get(&key).cloned().unwrap_or(FormulaValue::Empty))
            }
            "if" => {
                if args.len() < 3 {
                    return Err("if() requires 3 arguments".into());
                }
                Ok(if args[0].is_truthy() {
                    args[1].clone()
                } else {
                    args[2].clone()
                })
            }
            "empty" => {
                let v = arg(0);
                let is_empty = match v {
                    FormulaValue::Empty => true,
                    FormulaValue::Text(s) => s.trim().is_empty(),
                    _ => false,
                };
                Ok(FormulaValue::Bool(is_empty))
            }
            "concat" => Ok(FormulaValue::Text(
                args.iter()
                    .map(FormulaValue::as_display)
                    .collect::<Vec<_>>()
                    .join(""),
            )),
            "length" => Ok(FormulaValue::Number(
                arg(0).as_display().chars().count() as f64
            )),
            "lower" => Ok(FormulaValue::Text(arg(0).as_display().to_lowercase())),
            "upper" => Ok(FormulaValue::Text(arg(0).as_display().to_uppercase())),
            "trim" => Ok(FormulaValue::Text(arg(0).as_display().trim().to_string())),
            "contains" => Ok(FormulaValue::Bool(
                arg(0).as_display().contains(&arg(1).as_display()),
            )),
            "replace" => Ok(FormulaValue::Text(
                arg(0)
                    .as_display()
                    .replace(&arg(1).as_display(), &arg(2).as_display()),
            )),
            "slice" => {
                let s: Vec<char> = arg(0).as_display().chars().collect();
                let start = arg(1).as_number().unwrap_or(0.0).max(0.0) as usize;
                let end = args
                    .get(2)
                    .and_then(FormulaValue::as_number)
                    .map(|n| (n.max(0.0) as usize).min(s.len()))
                    .unwrap_or(s.len());
                if start >= s.len() || start >= end {
                    Ok(FormulaValue::Text(String::new()))
                } else {
                    Ok(FormulaValue::Text(s[start..end].iter().collect()))
                }
            }
            "round" => {
                let n = arg(0).as_number().unwrap_or(0.0);
                let places = args
                    .get(1)
                    .and_then(FormulaValue::as_number)
                    .unwrap_or(0.0)
                    .max(0.0) as i32;
                let factor = 10_f64.powi(places);
                Ok(FormulaValue::Number((n * factor).round() / factor))
            }
            "floor" => Ok(FormulaValue::Number(
                arg(0).as_number().unwrap_or(0.0).floor(),
            )),
            "ceil" => Ok(FormulaValue::Number(
                arg(0).as_number().unwrap_or(0.0).ceil(),
            )),
            "abs" => Ok(FormulaValue::Number(
                arg(0).as_number().unwrap_or(0.0).abs(),
            )),
            "pow" => Ok(FormulaValue::Number(
                arg(0)
                    .as_number()
                    .unwrap_or(0.0)
                    .powf(arg(1).as_number().unwrap_or(1.0)),
            )),
            "sqrt" => Ok(FormulaValue::Number(
                arg(0).as_number().unwrap_or(0.0).max(0.0).sqrt(),
            )),
            "min" => {
                let mut m = f64::INFINITY;
                for a in args {
                    if let Some(n) = a.as_number() {
                        m = m.min(n);
                    }
                }
                Ok(if m.is_finite() {
                    FormulaValue::Number(m)
                } else {
                    FormulaValue::Empty
                })
            }
            "max" => {
                let mut m = f64::NEG_INFINITY;
                for a in args {
                    if let Some(n) = a.as_number() {
                        m = m.max(n);
                    }
                }
                Ok(if m.is_finite() {
                    FormulaValue::Number(m)
                } else {
                    FormulaValue::Empty
                })
            }
            "tonumber" => Ok(arg(0)
                .as_number()
                .map(FormulaValue::Number)
                .unwrap_or(FormulaValue::Empty)),
            "format" => Ok(FormulaValue::Text(arg(0).as_display())),
            "today" => Ok(FormulaValue::Text(today_iso())),
            "now" => Ok(FormulaValue::Text(unix_to_iso_date(now_unix()))),
            "dateadd" => {
                let iso = arg(0).as_display();
                let days = arg(1).as_number().unwrap_or(0.0) as i64;
                shift_iso_days(&iso, days)
                    .map(FormulaValue::Text)
                    .ok_or_else(|| format!("Invalid date '{iso}'"))
            }
            "datebetween" => {
                let a = arg(0).as_display();
                let b = arg(1).as_display();
                days_between(&a, &b)
                    .map(|d| FormulaValue::Number(d as f64))
                    .ok_or_else(|| "Invalid date passed to dateBetween()".into())
            }
            other => Err(format!("Unknown formula function '{other}'")),
        }
    }
}

fn cmp_vals(a: &FormulaValue, b: &FormulaValue) -> Result<i32, String> {
    if let (Some(x), Some(y)) = (a.as_number(), b.as_number()) {
        Ok(if x < y {
            -1
        } else if x > y {
            1
        } else {
            0
        })
    } else {
        Ok(a.as_display().cmp(&b.as_display()) as i32)
    }
}

pub fn eval_formula(
    expr: &str,
    props: &BTreeMap<String, FormulaValue>,
) -> Result<FormulaValue, String> {
    if expr.trim().is_empty() {
        return Ok(FormulaValue::Empty);
    }
    let toks = tokenize(expr)?;
    let mut parser = Parser {
        toks,
        pos: 0,
        props,
    };
    let val = parser.parse_ternary()?;
    if !matches!(parser.peek(), Tok::Eof) {
        return Err("Unexpected trailing tokens in formula".into());
    }
    Ok(val)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_arithmetic_logic_strings_and_dates() {
        let mut props = BTreeMap::new();
        props.insert("Cost".into(), FormulaValue::Number(120.0));
        props.insert("Days".into(), FormulaValue::Number(3.0));
        props.insert("City".into(), FormulaValue::Text("Tokyo".into()));
        props.insert("Start".into(), FormulaValue::Text("2026-01-10".into()));

        assert_eq!(
            eval_formula("prop(\"Cost\") * prop(\"Days\") + 40", &props).unwrap(),
            FormulaValue::Number(400.0)
        );
        assert_eq!(
            eval_formula("if(Cost > 100, upper(City), lower(City))", &props).unwrap(),
            FormulaValue::Text("TOKYO".into())
        );
        assert_eq!(
            eval_formula("dateAdd(Start, Days)", &props).unwrap(),
            FormulaValue::Text("2026-01-13".into())
        );
        assert_eq!(
            eval_formula("dateBetween(Start, \"2026-01-20\")", &props).unwrap(),
            FormulaValue::Number(10.0)
        );
        assert!(eval_formula("10 / 0", &props).is_err());
        assert!(eval_formula("unknownFn(1)", &props).is_err());
    }
}
