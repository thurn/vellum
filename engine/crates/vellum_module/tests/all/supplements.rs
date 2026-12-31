//! The lists that a player brings beside their deck, read into checked identifiers.

use vellum_module::{
    AttractionCard, AttractionPrint, BuiltList, BuiltSupplement, DeckRole, SheetId,
};

const CATALOG: &[AttractionCard] = &[printed("1a", 0b10_0010), printed("1b", 0b10_0100)];

const fn printed(number: &'static str, lights: u8) -> AttractionCard {
    AttractionCard {
        name: "Test Ride",
        set: "tst",
        number,
        lights: vellum_card::Lights::from_mask(lights),
    }
}

fn list(role: DeckRole, cards: &[(u8, &str)]) -> BuiltList {
    BuiltList {
        role,
        cards: cards
            .iter()
            .map(|&(n, name)| (n, name.to_owned()))
            .collect(),
    }
}

#[test]
fn a_supplement_keeps_the_exact_printings_and_sheets_in_order() {
    let lists = [
        list(DeckRole::Library, &[(60, "Test Land")]),
        list(DeckRole::Attractions, &[(1, "tst:1b"), (2, "tst:1a")]),
        list(DeckRole::StickerSheets, &[(1, "sunf:48"), (1, "sunf:1")]),
    ];
    let read = BuiltSupplement::read(&lists, CATALOG).unwrap();
    assert_eq!(
        read.attractions,
        [AttractionPrint(1), AttractionPrint(0), AttractionPrint(0)]
    );
    assert_eq!(read.sheets, [SheetId::new(48), SheetId::new(1)]);
    assert_eq!(read.as_supplement().attractions, read.attractions);
    let none = BuiltSupplement::read(&lists[..1], CATALOG).unwrap();
    assert!(none.as_supplement().is_empty());
}

#[test]
fn a_supplement_refuses_a_name_an_unknown_printing_and_an_empty_entry() {
    for (role, entry) in [
        (DeckRole::Attractions, (1, "Test Ride")),
        (DeckRole::Attractions, (1, "tst:1c")),
        (DeckRole::Attractions, (1, "unf:1a")),
        (DeckRole::Attractions, (0, "tst:1a")),
        (DeckRole::StickerSheets, (1, "sunf:49")),
        (DeckRole::StickerSheets, (1, "sunf:0")),
        (DeckRole::StickerSheets, (1, "tst:1a")),
    ] {
        let lists = [list(role, &[entry])];
        assert!(BuiltSupplement::read(&lists, CATALOG).is_err(), "{entry:?}");
    }
}
