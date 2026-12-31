use crate::sheets::sheets_source;

use super::Scratch;

#[test]
fn each_sheet_file_fills_its_own_number_and_the_rest_stay_empty() {
    let scratch = Scratch::new("sheets-files");
    scratch.write("src/sheets/sheet_48.rs", "");
    scratch.write("src/sheets/sheet_02.rs", "");
    let out = scratch.0.join("out");
    std::fs::create_dir_all(&out).unwrap();
    let source = sheets_source(&scratch.0.join("src/sheets"), &out).unwrap();
    let table: Vec<&str> = source
        .split_once("= [\n")
        .unwrap()
        .1
        .lines()
        .take_while(|line| *line != "];")
        .map(str::trim)
        .collect();
    assert_eq!(table.len(), 48, "{source}");
    assert_eq!(table[1], "Some(&sheets::sheet_02::SHEET),");
    assert_eq!(table[47], "Some(&sheets::sheet_48::SHEET),");
    assert_eq!(table.iter().filter(|&&entry| entry == "None,").count(), 46);
    let text = "Some(vellum_card::sheet_card!(sheets::sheet_48::SHEET)),";
    assert_eq!(source.matches(text).count(), 1, "{source}");
}

#[test]
fn a_file_that_names_no_printed_sheet_fails_the_build() {
    for name in ["sheet_00.rs", "sheet_49.rs", "sheet_7.rs", "goblin.rs"] {
        let scratch = Scratch::new("sheets-names");
        scratch.write(&format!("src/sheets/{name}"), "");
        let error = sheets_source(&scratch.0.join("src/sheets"), &scratch.0).unwrap_err();
        assert!(error.contains(name), "{error}");
    }
}
