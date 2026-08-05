use std::{
    collections::HashSet,
    fs,
    path::{Path, PathBuf},
};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use tauri::AppHandle;

use crate::{
    backup,
    excel_engine::{self, ResolvedMapping, SheetPreview},
    matching::{self, DestinationRecord, MatchOutcome, PossibleLink, SourceRecord},
    profile::{self, Profile},
    report::{TransferDetails, TransferReport},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransferRequest {
    pub source_path: String,
    pub destination_path: String,
    pub profile: Profile,
    pub source_sheet_override: Option<String>,
    pub destination_sheet_override: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CommitRequest {
    pub transfer: TransferRequest,
    pub selected_possible_destination_rows: Vec<u32>,
    pub allow_overwrite: bool,
}

struct TransferPlan {
    destination_path: PathBuf,
    report: TransferReport,
}

#[tauri::command]
pub fn list_sheet_names(path: String) -> Result<Vec<String>, String> {
    excel_engine::list_sheet_names(Path::new(&path))
}

#[tauri::command]
pub fn preview_sheet(path: String, sheet_name: Option<String>) -> Result<SheetPreview, String> {
    excel_engine::preview_sheet(Path::new(&path), sheet_name.as_deref())
}

#[tauri::command]
pub fn list_profiles(app: AppHandle) -> Result<Vec<Profile>, String> {
    profile::load(&app)
}

#[tauri::command]
pub fn save_profile(app: AppHandle, profile: Profile) -> Result<Profile, String> {
    profile::upsert(&app, profile)
}

#[tauri::command]
pub fn delete_profile(app: AppHandle, id: String) -> Result<(), String> {
    profile::delete(&app, &id)
}

#[tauri::command]
pub fn dry_run_match(request: TransferRequest) -> Result<TransferReport, String> {
    Ok(build_plan(&request)?.report)
}

#[tauri::command]
pub fn commit_transfer(app: AppHandle, request: CommitRequest) -> Result<TransferReport, String> {
    let mut plan = build_plan(&request.transfer)?;
    if plan.report.is_blocked {
        return Err("REMAP stopped safely because duplicate matching keys must be fixed before any marks can be written.".into());
    }

    let selected_rows: HashSet<u32> = request
        .selected_possible_destination_rows
        .iter()
        .copied()
        .collect();
    let possible_by_row: std::collections::HashMap<u32, &PossibleLink> = plan
        .report
        .details
        .possible_links
        .iter()
        .map(|link| (link.destination_row, link))
        .collect();
    for row in &selected_rows {
        if !possible_by_row.contains_key(row) {
            return Err(format!(
                "Destination row {row} is not an available possible link. Please analyze the files again."
            ));
        }
    }

    let mut writes: Vec<(u32, f64, bool)> = plan
        .report
        .details
        .linked
        .iter()
        .map(|link| (link.destination_row, link.mark, link.overwrites_existing))
        .collect();
    writes.extend(selected_rows.iter().filter_map(|row| {
        possible_by_row
            .get(row)
            .map(|link| (link.destination_row, link.mark, link.overwrites_existing))
    }));
    writes.sort_by_key(|(row, _, _)| *row);

    let overwrite_count = writes.iter().filter(|(_, _, overwrite)| *overwrite).count();
    if overwrite_count > 0 && !request.allow_overwrite {
        return Err(format!(
            "{overwrite_count} selected Destination cell(s) already contain a value. Review them and explicitly allow replacement before writing."
        ));
    }
    if writes.is_empty() {
        return Err("There are no confirmed numeric marks to write.".into());
    }

    // The safety copy is created before the Destination workbook is opened for modification.
    let backup_path = backup::create_backup(&plan.destination_path)?;
    let mut destination_book = excel_engine::open_workbook(&plan.destination_path)?;
    for (row, mark, _) in &writes {
        excel_engine::set_numeric_cell(
            &mut destination_book,
            &plan.report.destination_mapping.sheet_name,
            plan.report.destination_mapping.value_column,
            *row,
            *mark,
        )?;
    }
    if let Err(error) = excel_engine::save_workbook(&destination_book, &plan.destination_path) {
        restore_backup(&backup_path, &plan.destination_path)?;
        return Err(format!(
            "The Destination could not be saved, so REMAP restored the original backup. {error}"
        ));
    }

    if let Err(error) = verify_writes(
        &plan.destination_path,
        &plan.report.destination_mapping,
        &writes,
    ) {
        restore_backup(&backup_path, &plan.destination_path)?;
        return Err(format!(
            "Post-save verification failed, so REMAP restored the original Destination. {error}"
        ));
    }

    plan.report.backup_path = Some(backup_path.to_string_lossy().into_owned());
    plan.report.written_count = writes.len();
    plan.report.overwrite_count = overwrite_count;
    plan.report.warnings.push(format!(
        "A safety backup was created before writing: {}",
        backup_path.display()
    ));
    let mut used_profile = request.transfer.profile;
    used_profile.last_used_at = Some(Utc::now().to_rfc3339());
    if !used_profile.id.trim().is_empty() {
        let _ = profile::upsert(&app, used_profile);
    }
    Ok(plan.report)
}

fn build_plan(request: &TransferRequest) -> Result<TransferPlan, String> {
    request.profile.validate()?;
    let source_path = PathBuf::from(request.source_path.trim());
    let destination_path = PathBuf::from(request.destination_path.trim());
    excel_engine::validate_xlsx_path(&source_path, "Source")?;
    excel_engine::validate_xlsx_path(&destination_path, "Destination")?;
    reject_same_file(&source_path, &destination_path)?;

    let source_book = excel_engine::open_workbook(&source_path)?;
    let destination_book = excel_engine::open_workbook(&destination_path)?;
    let source_mapping = excel_engine::resolve_mapping(
        &source_book,
        &request.profile.source,
        request.source_sheet_override.as_deref(),
        "Source",
    )?;
    let destination_mapping = excel_engine::resolve_mapping(
        &destination_book,
        &request.profile.destination,
        request.destination_sheet_override.as_deref(),
        "Destination",
    )?;

    let source_records = read_source_records(&source_book, &source_mapping)?;
    let destination_records = read_destination_records(&destination_book, &destination_mapping)?;
    if source_records.is_empty() {
        return Err("No data rows were found below the Source headers.".into());
    }
    if destination_records.is_empty() {
        return Err("No data rows were found below the Destination headers.".into());
    }
    let outcome = matching::match_records(
        &source_records,
        &destination_records,
        &request.profile.matching,
    );
    let report = report_from_outcome(request, source_mapping, destination_mapping, outcome);
    Ok(TransferPlan {
        destination_path,
        report,
    })
}

fn read_source_records(
    book: &umya_spreadsheet::Workbook,
    mapping: &ResolvedMapping,
) -> Result<Vec<SourceRecord>, String> {
    let sheet = book
        .sheet_by_name(&mapping.sheet_name)
        .map_err(|_| format!("Source sheet '{}' was not found.", mapping.sheet_name))?;
    let mut records = Vec::new();
    for row in (mapping.header_row + 1)..=sheet.highest_row() {
        let key = excel_engine::cell_text(sheet, mapping.key_column, row);
        let mark_text = excel_engine::cell_text(sheet, mapping.value_column, row);
        let name = mapping
            .name_column
            .map(|column| excel_engine::cell_text(sheet, column, row))
            .unwrap_or_default();
        if key.is_empty() && mark_text.is_empty() && name.is_empty() {
            continue;
        }
        records.push(SourceRecord {
            row,
            key,
            name,
            mark: excel_engine::cell_number(sheet, mapping.value_column, row),
        });
    }
    Ok(records)
}

fn read_destination_records(
    book: &umya_spreadsheet::Workbook,
    mapping: &ResolvedMapping,
) -> Result<Vec<DestinationRecord>, String> {
    let sheet = book
        .sheet_by_name(&mapping.sheet_name)
        .map_err(|_| format!("Destination sheet '{}' was not found.", mapping.sheet_name))?;
    let mut records = Vec::new();
    for row in (mapping.header_row + 1)..=sheet.highest_row() {
        let key = excel_engine::cell_text(sheet, mapping.key_column, row);
        let name = mapping
            .name_column
            .map(|column| excel_engine::cell_text(sheet, column, row))
            .unwrap_or_default();
        let existing_value = excel_engine::cell_existing_text(sheet, mapping.value_column, row);
        if key.is_empty() && name.is_empty() && existing_value.is_empty() {
            continue;
        }
        records.push(DestinationRecord {
            row,
            key,
            name,
            existing_value,
        });
    }
    Ok(records)
}

fn report_from_outcome(
    request: &TransferRequest,
    source_mapping: ResolvedMapping,
    destination_mapping: ResolvedMapping,
    outcome: MatchOutcome,
) -> TransferReport {
    let linked_count = outcome.linked.len();
    let possible_link_count = outcome.possible_links.len();
    let non_link_count = outcome.non_links.len();
    let overwrite_count = outcome
        .linked
        .iter()
        .filter(|link| link.overwrites_existing)
        .count();
    let is_blocked =
        !outcome.duplicate_source_keys.is_empty() || !outcome.duplicate_destination_keys.is_empty();
    let mut warnings = Vec::new();
    if !outcome.blank_source_key_rows.is_empty() {
        warnings.push(format!(
            "{} Source row(s) have a blank matching key and cannot be linked.",
            outcome.blank_source_key_rows.len()
        ));
    }
    if !outcome.blank_destination_key_rows.is_empty() {
        warnings.push(format!(
            "{} Destination row(s) have a blank matching key and will remain unchanged.",
            outcome.blank_destination_key_rows.len()
        ));
    }
    if overwrite_count > 0 {
        warnings.push(format!(
            "{overwrite_count} exact-match Destination cell(s) already contain a value. REMAP will require explicit overwrite permission."
        ));
    }
    TransferReport {
        run_at: Utc::now().to_rfc3339(),
        profile_id: request.profile.id.clone(),
        profile_name: request.profile.name.clone(),
        source_path: request.source_path.clone(),
        destination_path: request.destination_path.clone(),
        backup_path: None,
        source_mapping,
        destination_mapping,
        linked_count,
        possible_link_count,
        non_link_count,
        overwrite_count,
        written_count: 0,
        is_blocked,
        duplicate_source_keys: outcome.duplicate_source_keys,
        duplicate_destination_keys: outcome.duplicate_destination_keys,
        blank_source_key_rows: outcome.blank_source_key_rows,
        blank_destination_key_rows: outcome.blank_destination_key_rows,
        warnings,
        details: TransferDetails {
            linked: outcome.linked,
            possible_links: outcome.possible_links,
            non_links: outcome.non_links,
        },
    }
}

fn reject_same_file(source: &Path, destination: &Path) -> Result<(), String> {
    let source = fs::canonicalize(source)
        .map_err(|error| format!("Could not resolve the Source path: {error}"))?;
    let destination = fs::canonicalize(destination)
        .map_err(|error| format!("Could not resolve the Destination path: {error}"))?;
    if source == destination {
        return Err(
            "Source and Destination cannot be the same file. REMAP never modifies the Source workbook."
                .into(),
        );
    }
    Ok(())
}

fn verify_writes(
    path: &Path,
    mapping: &ResolvedMapping,
    writes: &[(u32, f64, bool)],
) -> Result<(), String> {
    let book = excel_engine::open_workbook(path)?;
    let sheet = book
        .sheet_by_name(&mapping.sheet_name)
        .map_err(|_| "The written sheet could not be reopened.".to_owned())?;
    for (row, expected, _) in writes {
        let actual =
            excel_engine::cell_number(sheet, mapping.value_column, *row).ok_or_else(|| {
                format!("Destination row {row} did not contain a numeric mark after saving.")
            })?;
        if (actual - expected).abs() > 1e-9 {
            return Err(format!(
                "Destination row {row} contains {actual}, but {expected} was expected."
            ));
        }
    }
    Ok(())
}

fn restore_backup(backup: &Path, destination: &Path) -> Result<(), String> {
    fs::copy(backup, destination)
        .map(|_| ())
        .map_err(|error| format!("The backup could not be restored automatically: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::matching::LinkedRow;

    #[test]
    fn report_counts_overwrites_without_counting_possible_links() {
        let request = TransferRequest {
            source_path: "source.xlsx".into(),
            destination_path: "destination.xlsx".into(),
            profile: Profile {
                schema_version: 1,
                id: "p1".into(),
                name: "Test".into(),
                created_at: String::new(),
                updated_at: String::new(),
                last_used_at: None,
                source: crate::profile::WorkbookMapping {
                    sheet_name: None,
                    header_row_hint: None,
                    key_header: "ID".into(),
                    value_header: "Mark".into(),
                    name_header: None,
                },
                destination: crate::profile::WorkbookMapping {
                    sheet_name: None,
                    header_row_hint: None,
                    key_header: "ID".into(),
                    value_header: "Mark".into(),
                    name_header: None,
                },
                matching: Default::default(),
            },
            source_sheet_override: None,
            destination_sheet_override: None,
        };
        let mapping = ResolvedMapping {
            sheet_name: "Sheet1".into(),
            header_row: 1,
            key_column: 1,
            key_column_letter: "A".into(),
            value_column: 2,
            value_column_letter: "B".into(),
            name_column: None,
            name_column_letter: None,
        };
        let outcome = MatchOutcome {
            linked: vec![LinkedRow {
                destination_row: 2,
                source_row: 2,
                key: "1".into(),
                name: String::new(),
                mark: 50.0,
                existing_value: "10".into(),
                overwrites_existing: true,
            }],
            ..Default::default()
        };
        let report = report_from_outcome(&request, mapping.clone(), mapping, outcome);
        assert_eq!(report.linked_count, 1);
        assert_eq!(report.overwrite_count, 1);
        assert!(!report.is_blocked);
    }

    #[test]
    #[ignore = "requires REMAP_REAL_SOURCE_FILE and REMAP_REAL_DEST_FILE; writes only to a temporary copy"]
    fn real_pair_resolves_headers_matches_students_and_preserves_source() {
        let source_path = std::env::var("REMAP_REAL_SOURCE_FILE")
            .expect("set REMAP_REAL_SOURCE_FILE to the real Source .xlsx");
        let destination_path = std::env::var("REMAP_REAL_DEST_FILE")
            .expect("set REMAP_REAL_DEST_FILE to the real Destination .xlsx");
        let temporary = tempfile::tempdir().expect("temporary directory");
        let destination_copy = temporary.path().join("destination-copy.xlsx");
        std::fs::copy(&destination_path, &destination_copy).expect("copy Destination");
        let source_before = std::fs::read(&source_path).expect("read Source before test");

        let request = TransferRequest {
            source_path: source_path.clone(),
            destination_path: destination_copy.to_string_lossy().into_owned(),
            profile: Profile {
                schema_version: 1,
                id: "real-pair-test".into(),
                name: "Real pair header-resolution test".into(),
                created_at: String::new(),
                updated_at: String::new(),
                last_used_at: None,
                source: crate::profile::WorkbookMapping {
                    sheet_name: Some("Mid Term".into()),
                    header_row_hint: None,
                    key_header: "Student ID".into(),
                    value_header: "MT Total".into(),
                    name_header: None,
                },
                destination: crate::profile::WorkbookMapping {
                    sheet_name: None,
                    header_row_hint: None,
                    key_header: "Student ID".into(),
                    value_header: "Mark".into(),
                    name_header: None,
                },
                matching: Default::default(),
            },
            source_sheet_override: None,
            destination_sheet_override: None,
        };

        let plan = build_plan(&request).expect("analyze the real workbook pair");
        assert_eq!(plan.report.source_mapping.value_column_letter, "N");
        assert_eq!(plan.report.destination_mapping.value_column_letter, "C");
        assert_eq!(plan.report.linked_count, 36);
        assert_eq!(plan.report.possible_link_count, 0);
        assert_eq!(plan.report.non_link_count, 0);
        assert!(!plan.report.is_blocked);

        let backup = backup::create_backup(&plan.destination_path).expect("create backup");
        assert!(backup.exists());
        let mut book = excel_engine::open_workbook(&plan.destination_path).expect("open copy");
        let writes: Vec<_> = plan
            .report
            .details
            .linked
            .iter()
            .map(|link| (link.destination_row, link.mark, link.overwrites_existing))
            .collect();
        for (row, mark, _) in &writes {
            excel_engine::set_numeric_cell(
                &mut book,
                &plan.report.destination_mapping.sheet_name,
                plan.report.destination_mapping.value_column,
                *row,
                *mark,
            )
            .expect("write mark to temporary copy");
        }
        excel_engine::save_workbook(&book, &plan.destination_path).expect("save temporary copy");
        verify_writes(
            &plan.destination_path,
            &plan.report.destination_mapping,
            &writes,
        )
        .expect("verify every written mark");
        let source_after = std::fs::read(&source_path).expect("read Source after test");
        assert_eq!(source_before, source_after, "Source workbook bytes changed");
    }
}
