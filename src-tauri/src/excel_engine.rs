//! Excel read/modify/write helpers.
//!
//! Confirmed against `umya-spreadsheet` 3.0.1:
//! - read: `umya_spreadsheet::reader::xlsx::read(path)`
//! - write: `umya_spreadsheet::writer::xlsx::write(&book, path)`
//! - sheets: `book.sheet_collection()` / `book.sheet_by_name_mut(...)`
//! - cell read: `sheet.cell((column, row))` returns `Option<&Cell>`
//! - numeric write: `sheet.cell_mut((column, row)).set_value_number(value)`

use std::{collections::HashMap, path::Path};

use serde::{Deserialize, Serialize};
use umya_spreadsheet::{Workbook, Worksheet};

use crate::profile::WorkbookMapping;

const MAX_HEADER_SCAN_ROWS: u32 = 30;
const MAX_PREVIEW_COLUMNS: u32 = 40;
const PREVIEW_DATA_ROWS: u32 = 12;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct HeaderColumn {
    pub column_index: u32,
    pub column_letter: String,
    pub label: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct PreviewRow {
    pub row_number: u32,
    pub cells: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct SheetPreview {
    pub sheet_name: String,
    pub header_row: u32,
    pub highest_column: u32,
    pub highest_row: u32,
    pub headers: Vec<HeaderColumn>,
    pub rows: Vec<PreviewRow>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct ResolvedMapping {
    pub sheet_name: String,
    pub header_row: u32,
    pub key_column: u32,
    pub key_column_letter: String,
    pub value_column: u32,
    pub value_column_letter: String,
    pub name_column: Option<u32>,
    pub name_column_letter: Option<String>,
}

pub fn validate_xlsx_path(path: &Path, role: &str) -> Result<(), String> {
    if !path.exists() {
        return Err(format!(
            "The {role} file no longer exists: {}",
            path.display()
        ));
    }
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default();
    if !extension.eq_ignore_ascii_case("xlsx") {
        return Err(format!(
            "REMAP currently supports .xlsx files only. The selected {role} file is '{}'.",
            path.display()
        ));
    }
    Ok(())
}

pub fn open_workbook(path: &Path) -> Result<Workbook, String> {
    umya_spreadsheet::reader::xlsx::read(path)
        .map_err(|error| format!("Could not open '{}': {error}", path.display()))
}

pub fn save_workbook(book: &Workbook, path: &Path) -> Result<(), String> {
    umya_spreadsheet::writer::xlsx::write(book, path)
        .map_err(|error| format!("Could not save '{}': {error}", path.display()))
}

pub fn set_numeric_cell(
    book: &mut Workbook,
    sheet_name: &str,
    column: u32,
    row: u32,
    value: f64,
) -> Result<(), String> {
    let sheet = book
        .sheet_by_name_mut(sheet_name)
        .map_err(|_| format!("Sheet '{sheet_name}' was not found."))?;
    sheet.cell_mut((column, row)).set_value_number(value);
    Ok(())
}

pub fn list_sheet_names_from_book(book: &Workbook) -> Vec<String> {
    book.sheet_collection()
        .iter()
        .map(|sheet| sheet.name().to_owned())
        .collect()
}

pub fn list_sheet_names(path: &Path) -> Result<Vec<String>, String> {
    validate_xlsx_path(path, "workbook")?;
    let book = open_workbook(path)?;
    Ok(list_sheet_names_from_book(&book))
}

pub fn cell_text(sheet: &Worksheet, column: u32, row: u32) -> String {
    sheet
        .cell((column, row))
        .map(|cell| cell.value().trim().to_owned())
        .unwrap_or_default()
}

pub fn cell_number(sheet: &Worksheet, column: u32, row: u32) -> Option<f64> {
    let cell = sheet.cell((column, row))?;
    cell.value_number()
        .or_else(|| cell.value().trim().parse::<f64>().ok())
}

pub fn cell_existing_text(sheet: &Worksheet, column: u32, row: u32) -> String {
    let Some(cell) = sheet.cell((column, row)) else {
        return String::new();
    };
    let formula = cell.formula().trim();
    if !formula.is_empty() {
        return format!("={formula}");
    }
    cell.value().trim().to_owned()
}

pub fn normalize_header(value: &str) -> String {
    value
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_uppercase()
}

pub fn column_index_to_letters(mut index: u32) -> String {
    if index == 0 {
        return String::new();
    }
    let mut letters = Vec::new();
    while index > 0 {
        let remainder = ((index - 1) % 26) as u8;
        letters.push((b'A' + remainder) as char);
        index = (index - 1) / 26;
    }
    letters.iter().rev().collect()
}

pub fn guess_header_row(sheet: &Worksheet) -> u32 {
    let (highest_column, highest_row) = sheet.highest_column_and_row();
    let column_limit = highest_column.clamp(1, MAX_PREVIEW_COLUMNS);
    let row_limit = highest_row.clamp(1, MAX_HEADER_SCAN_ROWS);
    let mut best = (1u32, 0usize);
    for row in 1..=row_limit {
        let non_empty = (1..=column_limit)
            .filter(|column| !cell_text(sheet, *column, row).is_empty())
            .count();
        if non_empty > best.1 {
            best = (row, non_empty);
        }
    }
    best.0
}

fn headers_at_row(sheet: &Worksheet, row: u32) -> HashMap<String, Vec<u32>> {
    let highest_column = sheet.highest_column().min(250);
    let mut headers: HashMap<String, Vec<u32>> = HashMap::new();
    for column in 1..=highest_column {
        let label = normalize_header(&cell_text(sheet, column, row));
        if !label.is_empty() {
            headers.entry(label).or_default().push(column);
        }
    }
    headers
}

fn find_required_headers(
    sheet: &Worksheet,
    header_hint: Option<u32>,
    required: &[String],
) -> Result<(u32, HashMap<String, u32>), String> {
    let highest_row = sheet.highest_row().max(1);
    let mut candidate_rows = Vec::new();
    if let Some(hint) = header_hint.filter(|row| *row > 0 && *row <= highest_row) {
        candidate_rows.push(hint);
    }
    let guessed = guess_header_row(sheet);
    if !candidate_rows.contains(&guessed) {
        candidate_rows.push(guessed);
    }
    for row in 1..=highest_row.min(MAX_HEADER_SCAN_ROWS) {
        if !candidate_rows.contains(&row) {
            candidate_rows.push(row);
        }
    }

    for row in candidate_rows {
        let headers = headers_at_row(sheet, row);
        let mut resolved = HashMap::new();
        let mut valid = true;
        for required_header in required {
            let normalized = normalize_header(required_header);
            match headers.get(&normalized) {
                Some(columns) if columns.len() == 1 => {
                    resolved.insert(normalized, columns[0]);
                }
                _ => {
                    valid = false;
                    break;
                }
            }
        }
        if valid {
            return Ok((row, resolved));
        }
    }
    Err(format!(
        "Could not find one unique column for each required header: {}",
        required.join(", ")
    ))
}

pub fn resolve_mapping(
    book: &Workbook,
    mapping: &WorkbookMapping,
    sheet_override: Option<&str>,
    role: &str,
) -> Result<ResolvedMapping, String> {
    let mut required = vec![mapping.key_header.clone(), mapping.value_header.clone()];
    if let Some(name) = mapping
        .name_header
        .as_ref()
        .filter(|value| !value.trim().is_empty())
    {
        required.push(name.clone());
    }

    let try_sheet = |sheet_name: &str| -> Result<ResolvedMapping, String> {
        let sheet = book
            .sheet_by_name(sheet_name)
            .map_err(|_| format!("Sheet '{sheet_name}' was not found in the {role} file."))?;
        let (header_row, columns) =
            find_required_headers(sheet, mapping.header_row_hint, &required)?;
        let key_column = columns[&normalize_header(&mapping.key_header)];
        let value_column = columns[&normalize_header(&mapping.value_header)];
        let name_column = mapping
            .name_header
            .as_ref()
            .filter(|value| !value.trim().is_empty())
            .and_then(|header| columns.get(&normalize_header(header)).copied());
        Ok(ResolvedMapping {
            sheet_name: sheet_name.to_owned(),
            header_row,
            key_column,
            key_column_letter: column_index_to_letters(key_column),
            value_column,
            value_column_letter: column_index_to_letters(value_column),
            name_column,
            name_column_letter: name_column.map(column_index_to_letters),
        })
    };

    if let Some(override_name) = sheet_override.filter(|name| !name.trim().is_empty()) {
        return try_sheet(override_name).map_err(|error| format!("{role}: {error}"));
    }
    if let Some(preferred) = mapping.sheet_name.as_deref() {
        if let Ok(resolved) = try_sheet(preferred) {
            return Ok(resolved);
        }
    }

    let mut matches = Vec::new();
    for sheet in book.sheet_collection() {
        if let Ok(resolved) = try_sheet(sheet.name()) {
            matches.push(resolved);
        }
    }
    match matches.len() {
        1 => Ok(matches.remove(0)),
        0 => Err(format!(
            "The {role} workbook does not contain a sheet with the configured headers: {}. Open Manage Profiles if the column names changed.",
            required.join(", ")
        )),
        _ => Err(format!(
            "More than one {role} sheet contains the configured headers. Choose the sheet before continuing: {}",
            matches
                .iter()
                .map(|item| item.sheet_name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        )),
    }
}

pub fn preview_sheet(path: &Path, requested_sheet: Option<&str>) -> Result<SheetPreview, String> {
    validate_xlsx_path(path, "workbook")?;
    let book = open_workbook(path)?;
    let sheet_name = match requested_sheet.filter(|value| !value.trim().is_empty()) {
        Some(value) => value.to_owned(),
        None => book
            .sheet_collection()
            .first()
            .ok_or_else(|| "This workbook contains no worksheets.".to_owned())?
            .name()
            .to_owned(),
    };
    let sheet = book
        .sheet_by_name(&sheet_name)
        .map_err(|_| format!("Sheet '{sheet_name}' was not found."))?;
    let (highest_column, highest_row) = sheet.highest_column_and_row();
    let header_row = guess_header_row(sheet);
    let column_limit = highest_column.clamp(1, MAX_PREVIEW_COLUMNS);
    let headers = (1..=column_limit)
        .filter_map(|column| {
            let label = cell_text(sheet, column, header_row);
            (!label.is_empty()).then(|| HeaderColumn {
                column_index: column,
                column_letter: column_index_to_letters(column),
                label,
            })
        })
        .collect();
    let start_row = header_row.saturating_sub(2).max(1);
    let end_row = (header_row + PREVIEW_DATA_ROWS).min(highest_row.max(header_row));
    let rows = (start_row..=end_row)
        .map(|row| PreviewRow {
            row_number: row,
            cells: (1..=column_limit)
                .map(|column| cell_text(sheet, column, row))
                .collect(),
        })
        .collect();
    Ok(SheetPreview {
        sheet_name,
        header_row,
        highest_column,
        highest_row,
        headers,
        rows,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_letters_cross_excel_boundaries() {
        assert_eq!(column_index_to_letters(1), "A");
        assert_eq!(column_index_to_letters(26), "Z");
        assert_eq!(column_index_to_letters(27), "AA");
        assert_eq!(column_index_to_letters(52), "AZ");
        assert_eq!(column_index_to_letters(53), "BA");
    }

    #[test]
    fn header_normalization_ignores_case_and_extra_spaces() {
        assert_eq!(normalize_header("  Student   Id "), "STUDENT ID");
    }
}
