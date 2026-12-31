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
    // A guest's message can hold millions of entries.
    let most = list(DeckRole::StickerSheets, &[(255, "sunf:1")]);
    assert!(BuiltSupplement::read(&[most], CATALOG).is_ok());
    let more = list(DeckRole::StickerSheets, &[(255, "sunf:1"), (1, "sunf:1")]);
    assert!(BuiltSupplement::read(&[more], CATALOG).is_err());
}

/// Twelve Attractions, `tst:1a` to `tst:12a`, and a second printing of the first, `tst:1b`.
const PRINTED: &[AttractionCard] = {
    const fn named(name: &'static str, number: &'static str) -> AttractionCard {
        AttractionCard {
            name,
            ..printed(number, 0b10_0010)
        }
    }
    &[
        named("One", "1a"),
        named("Two", "2a"),
        named("Three", "3a"),
        named("Four", "4a"),
        named("Five", "5a"),
        named("Six", "6a"),
        named("Seven", "7a"),
        named("Eight", "8a"),
        named("Nine", "9a"),
        named("Ten", "10a"),
        named("Eleven", "11a"),
        named("One", "1b"),
    ]
};

fn brought(attractions: &[u16], sheets: &[u8]) -> BuiltSupplement {
    BuiltSupplement {
        attractions: attractions.iter().copied().map(AttractionPrint).collect(),
        sheets: sheets.iter().copied().map(SheetId::new).collect(),
    }
}

/// The id of the message that refuses `picks`, or nothing when they are legal.
fn refusal(picks: &BuiltSupplement, pool: Option<&BuiltSupplement>) -> Option<String> {
    let reason = picks.check(PRINTED, pool).err()?;
    Some(format!("{reason:?}"))
}

#[test]
fn a_constructed_player_brings_ten_different_attractions_or_sheets_or_none() {
    let ten: Vec<u16> = (0..10).collect();
    let sheets: Vec<u8> = (1..=10).collect();
    for legal in [
        brought(&[], &[]),
        brought(&ten, &[]),
        brought(&[], &sheets),
        brought(&ten, &sheets),
    ] {
        assert_eq!(refusal(&legal, None), None, "{legal:?}");
    }
    let mut same_name = ten.clone();
    same_name.push(11);
    let mut same_sheet = sheets.clone();
    same_sheet.push(3);
    for illegal in [
        brought(&ten[..9], &[]),
        brought(&same_name, &sheets),
        brought(&[], &sheets[..9]),
        brought(&ten, &same_sheet),
        // Ten cards, but only nine names.
        brought(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 11], &[]),
    ] {
        assert!(refusal(&illegal, None).is_some(), "{illegal:?}");
    }
}

#[test]
fn a_limited_player_brings_only_what_they_opened() {
    let pool = brought(&[0, 0, 11, 4], &[7, 7, 9, 12, 13]);
    for legal in [
        brought(&[], &[]),
        brought(&[0, 0, 11], &[]),
        brought(&[0, 0, 11, 4], &[7, 7, 9]),
        brought(&[], &[12]),
    ] {
        assert_eq!(refusal(&legal, Some(&pool)), None, "{legal:?}");
    }
    for illegal in [
        brought(&[0, 0], &[]),
        brought(&[0, 0, 0], &[]),
        brought(&[0, 4, 5], &[]),
        // The other printing of an opened Attraction has other lights.
        brought(&[0, 11, 11], &[]),
        brought(&[], &[7, 7, 9, 12]),
        brought(&[], &[9, 9]),
        brought(&[], &[8]),
    ] {
        assert!(refusal(&illegal, Some(&pool)).is_some(), "{illegal:?}");
    }
}
