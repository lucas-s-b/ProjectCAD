//! The spreadsheet (FreeCAD Spreadsheet): cells by address ("A1") holding numbers with units, formulas (`=A1*2`,
//! with cell references, parameters, units and functions) or text. A cell with an alias is a model parameter of
//! that name, so features follow the sheet.
use crate::document::{Command, Document};
use cad_params::Value;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Columns A to Z and rows 1 to 999.
pub const COLS: u8 = 26;
pub const ROWS: u32 = 999;

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Cell {
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
}

/// What a cell shows.
#[derive(Debug, Clone, PartialEq)]
pub enum CellValue {
    Empty,
    Number(Value),
    Text(String),
    Error(String),
}

/// (column 0.., row 1..) of an address such as "B12"; None for anything else.
pub fn parse_addr(s: &str) -> Option<(u8, u32)> {
    let mut chars = s.chars();
    let c = chars.next().filter(char::is_ascii_uppercase)?;
    let row: u32 = chars.as_str().parse().ok()?;
    (chars.as_str().chars().all(|d| d.is_ascii_digit()) && (1..=ROWS).contains(&row) && !chars.as_str().starts_with('0'))
        .then_some((c as u8 - b'A', row))
}

pub fn addr(col: u8, row: u32) -> String {
    format!("{}{row}", (b'A' + col) as char)
}

/// `src` with each identifier passed through `f` (other characters kept).
fn map_identifiers(src: &str, f: &mut dyn FnMut(&str) -> Result<String, String>) -> Result<String, String> {
    let mut out = String::new();
    let mut word = String::new();
    for ch in src.chars().chain(std::iter::once('\0')) {
        if ch.is_ascii_alphanumeric() || ch == '_' {
            word.push(ch);
            continue;
        }
        if !word.is_empty() {
            // A word starting with a digit is a number such as "2" or "1e3".
            if word.starts_with(|c: char| c.is_ascii_digit()) {
                out.push_str(&word);
            } else {
                out.push_str(&f(&word)?);
            }
            word.clear();
        }
        if ch != '\0' {
            out.push(ch);
        }
    }
    Ok(out)
}

impl Document {
    pub fn cells(&self) -> impl Iterator<Item = (&String, &Cell)> {
        self.sheet.iter()
    }

    pub fn cell(&self, addr: &str) -> Option<&Cell> {
        self.sheet.get(addr)
    }

    /// The cell's formula with every cell reference replaced by that cell's own formula in brackets, so it reads in
    /// terms of parameters only; an empty cell counts as 0. Err for a reference loop or a text cell in a formula.
    pub fn cell_expr(&self, at: &str) -> Result<String, String> {
        self.cell_expr_from(at, &mut BTreeSet::new())
    }

    fn cell_expr_from(&self, at: &str, path: &mut BTreeSet<String>) -> Result<String, String> {
        let Some(cell) = self.sheet.get(at).filter(|c| !c.content.trim().is_empty()) else { return Ok("0".into()) };
        if !path.insert(at.to_string()) {
            return Err(format!("circular reference through {at}"));
        }
        let src = cell.content.trim().strip_prefix('=').unwrap_or(cell.content.trim());
        let out = map_identifiers(src, &mut |w| match parse_addr(w) {
            Some(_) => Ok(format!("({})", self.cell_expr_from(w, path)?)),
            None => Ok(w.to_string()),
        });
        path.remove(at);
        out
    }

    /// What the cell shows: a value, the text of a cell that is not a formula and does not evaluate, or the error of
    /// a formula (content starting with `=`).
    pub fn cell_value(&self, at: &str) -> CellValue {
        let Some(cell) = self.sheet.get(at).filter(|c| !c.content.trim().is_empty()) else { return CellValue::Empty };
        let formula = cell.content.trim_start().starts_with('=');
        match self.cell_expr(at).and_then(|e| self.params.eval_expr(&e).map_err(|e| e.to_string())) {
            Ok(v) => CellValue::Number(v),
            Err(e) if formula => CellValue::Error(e),
            Err(_) => CellValue::Text(cell.content.clone()),
        }
    }

    /// The commands that make the sheet's aliases match the parameters after `cells` replace those addresses: a
    /// `SetCell` for each, then `SetParam` for every alias whose formula changed and for aliases that went away.
    /// Err when an alias would take over a parameter the sheet does not own, or two cells share an alias.
    pub fn set_cells(&self, cells: Vec<(String, Option<Cell>)>) -> Result<Vec<Command>, String> {
        let owned: BTreeSet<String> = self.sheet.values().filter_map(|c| c.alias.clone()).collect();
        let mut after = self.clone();
        let mut cmds = Vec::new();
        for (at, cell) in cells {
            if parse_addr(&at).is_none() {
                return Err(format!("{at} is not a cell address"));
            }
            let cell = cell.filter(|c| !c.content.trim().is_empty() || c.alias.is_some());
            match &cell {
                Some(c) => after.sheet.insert(at.clone(), c.clone()),
                None => after.sheet.remove(&at),
            };
            cmds.push(Command::SetCell { at, cell });
        }
        let mut aliases: BTreeMap<String, String> = BTreeMap::new();
        for (at, c) in &after.sheet {
            let Some(alias) = &c.alias else { continue };
            if parse_addr(alias).is_some() || alias.trim().is_empty() || !alias.chars().all(|ch| ch.is_ascii_alphanumeric() || ch == '_') || alias.starts_with(|ch: char| ch.is_ascii_digit()) {
                return Err(format!("{alias} cannot be an alias: use a name such as width or hole_d"));
            }
            if !owned.contains(alias) && self.params.get(alias).is_some() {
                return Err(format!("a parameter {alias} exists already"));
            }
            if aliases.insert(alias.clone(), after.cell_expr(at)?).is_some() {
                return Err(format!("two cells have the alias {alias}"));
            }
        }
        for (name, expr) in &aliases {
            if self.params.get(name) != Some(expr.as_str()) {
                cmds.push(Command::SetParam { name: name.clone(), expr: Some(expr.clone()) });
            }
        }
        cmds.extend(owned.into_iter().filter(|a| !aliases.contains_key(a) && self.params.get(a).is_some()).map(|name| Command::SetParam { name, expr: None }));
        Ok(cmds)
    }

    pub(crate) fn apply_cell(&mut self, at: String, cell: Option<Cell>) -> Command {
        let old = match cell {
            Some(c) => self.sheet.insert(at.clone(), c),
            None => self.sheet.remove(&at),
        };
        Command::SetCell { at, cell: old }
    }
}

#[cfg(test)]
#[path = "sheet_tests.rs"]
mod tests;
