//! The table of every sticker, from the file that lists the printed sheets.

use crate::stickers::{read, source};

fn sheet(number: u32, name: &str, text: &str) -> String {
    let sheets = serde_json::json!([{ "number": number, "name": name, "oracle_text": text }]);
    serde_json::json!({ "sheets": sheets }).to_string()
}

const TEXT: &str = "{TK}{TK} — Haste\n{TK}{TK}{TK} — Flying\n{TK}{TK} — 1/4\n{TK}{TK}{TK} — 5/3";

#[test]
fn a_sheet_has_names_pictures_abilities_and_sizes_in_that_order() {
    let table = source(&sheet(1, "Eldrazi Guacamole Tightrope", TEXT)).unwrap();
    let faces: Vec<&str> = table
        .split("StickerDef { tickets: ")
        .skip(1)
        .map(|slot| slot.split(" }").next().unwrap())
        .collect();
    assert_eq!(
        faces,
        [
            "0, face: StickerFace::Name(\"Eldrazi\")",
            "0, face: StickerFace::Name(\"Guacamole\")",
            "0, face: StickerFace::Name(\"Tightrope\")",
            "0, face: StickerFace::Art(0)",
            "0, face: StickerFace::Art(1)",
            "0, face: StickerFace::Art(2)",
            "2, face: StickerFace::Ability(&[])",
            "3, face: StickerFace::Ability(&[])",
            "2, face: StickerFace::PowerToughness(1, 4)",
            "3, face: StickerFace::PowerToughness(5, 3)",
        ]
    );
}

#[test]
fn a_sheet_of_another_shape_is_refused() {
    assert!(source(&sheet(2, "Out Of Place", TEXT)).is_err());
    assert!(source(&sheet(1, "Four Words In It", TEXT)).is_err());
    let one_size = TEXT.rsplit_once('\n').unwrap().0;
    assert!(source(&sheet(1, "One Size Only", one_size)).is_err());
    let free = TEXT.replace("{TK}{TK} — 1/4", "1/4");
    assert!(source(&sheet(1, "No Printed Cost", &free)).is_err());
}

#[test]
fn every_printed_sheet_is_read_and_a_name_of_two_words_is_one_sticker() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let table = read(&root).unwrap();
    assert_eq!(table.matches("StickerDef { tickets").count(), 480);
    assert_eq!(table.matches("Name(").count(), 144);
    assert!(table.contains("Name(\"Hot Dog\")"));
}
