use remap_lib::excel_engine::{open_workbook, save_workbook, set_numeric_cell};
use std::collections::BTreeMap;

type CellSnapshot = (String, String, String);

fn snapshot_cells(book: &umya_spreadsheet::Workbook) -> BTreeMap<(String, String), CellSnapshot> {
    let mut snapshot = BTreeMap::new();
    for sheet in book.sheet_collection() {
        for cell in sheet.cells_sorted() {
            snapshot.insert(
                (sheet.name().to_owned(), cell.coordinate().to_string()),
                (
                    cell.value().to_string(),
                    cell.formula().to_owned(),
                    format!("{:?}", cell.style()),
                ),
            );
        }
    }
    snapshot
}

#[test]
fn numeric_write_round_trips_without_touching_unrelated_cells() {
    let temp = tempfile::tempdir().expect("temporary directory");
    let original_path = temp.path().join("original.xlsx");
    let written_path = temp.path().join("written.xlsx");

    let mut book = umya_spreadsheet::new_file();
    let sheet = book.sheet_by_name_mut("Sheet1").expect("Sheet1");
    sheet.cell_mut("A1").set_value("Student ID");
    sheet.cell_mut("B1").set_value("Mark");
    sheet.cell_mut("A2").set_value("24-00001-1");
    sheet.cell_mut("B2").set_value_number(61);
    sheet.cell_mut("C2").set_formula("SUM(B2, 5)");
    sheet.style_mut("A1").set_background_color("D9EAF7");
    sheet.style_mut("A1").font_mut().set_bold(true);
    sheet.add_merge_cells("D1:E1");
    sheet.cell_mut("D1").set_value("Untouched merged title");
    umya_spreadsheet::writer::xlsx::write(&book, &original_path).expect("write fixture");

    let mut loaded = open_workbook(&original_path).expect("open fixture");
    let before = loaded.sheet_by_name("Sheet1").expect("Sheet1");
    let untouched_value = before.cell("A2").expect("A2").value().to_string();
    let untouched_formula = before.cell("C2").expect("C2").formula().to_owned();
    let untouched_style = format!("{:?}", before.style("A1"));

    set_numeric_cell(&mut loaded, "Sheet1", 2, 2, 88.5).expect("write numeric mark");
    save_workbook(&loaded, &written_path).expect("save modified workbook");

    let reopened = open_workbook(&written_path).expect("reopen modified workbook");
    let sheet = reopened.sheet_by_name("Sheet1").expect("Sheet1");
    assert_eq!(sheet.cell("B2").expect("B2").value(), "88.5");
    assert_eq!(sheet.cell("A2").expect("A2").value(), untouched_value);
    assert_eq!(sheet.cell("C2").expect("C2").formula(), untouched_formula);
    assert_eq!(format!("{:?}", sheet.style("A1")), untouched_style);
    assert_eq!(
        sheet.cell("D1").expect("D1").value(),
        "Untouched merged title"
    );
}

#[test]
#[ignore = "requires REMAP_REAL_DEST_FILE; never stores real student data in the repository"]
fn real_destination_round_trip_preserves_every_other_populated_cell() {
    let real_path = std::env::var("REMAP_REAL_DEST_FILE")
        .expect("set REMAP_REAL_DEST_FILE to a representative .xlsx destination file");
    let temp = tempfile::tempdir().expect("temporary directory");
    let copied_path = temp.path().join("destination-copy.xlsx");
    let written_path = temp.path().join("destination-written.xlsx");
    std::fs::copy(&real_path, &copied_path).expect("copy representative workbook");

    let mut before_book = open_workbook(&copied_path).expect("open representative workbook");
    let target_sheet = before_book
        .sheet_collection()
        .first()
        .expect("at least one sheet")
        .name()
        .to_owned();
    let target_key = (target_sheet.clone(), "C2".to_owned());
    let mut before = snapshot_cells(&before_book);
    before.remove(&target_key);

    set_numeric_cell(&mut before_book, &target_sheet, 3, 2, 73.25)
        .expect("write temporary numeric mark");
    save_workbook(&before_book, &written_path).expect("save representative workbook");

    let after_book = open_workbook(&written_path).expect("reopen representative workbook");
    let mut after = snapshot_cells(&after_book);
    after.remove(&target_key);
    assert_eq!(after, before, "an unrelated populated cell changed");
    assert_eq!(
        after_book
            .sheet_by_name(&target_sheet)
            .expect("target sheet")
            .cell("C2")
            .expect("C2")
            .value(),
        "73.25"
    );
}
