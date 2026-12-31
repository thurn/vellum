//! The catalog of Attraction printings, read from `data/supplements.json`.

use vellum_card::{AttractionPrint, Supplement};
use vellum_cards::{CARDS, names};
use vellum_engine::{Format, GameTable, TableError};

/// Every printing has a name, a place in its set and at least two lights, 6 among them and never 1.
#[test]
fn every_printing_is_lit_on_six_and_dark_on_one() {
    assert_eq!(CARDS.attractions().len(), 87);
    for card in CARDS.attractions() {
        assert!(!card.name.is_empty() && card.set == "unf", "{card:?}");
        assert!(card.lights.has(6) && !card.lights.has(1), "{card:?}");
    }
}

/// The library's scenarios name these two printings by number.
#[test]
fn information_booth_has_its_own_lights_in_each_printing() {
    let printed = |number: u16| CARDS.attraction(AttractionPrint(number)).unwrap();
    for (number, collector, lit) in [(49, "218a", 2), (50, "218b", 3)] {
        let card = printed(number);
        assert_eq!(
            (card.name, card.number),
            (names::INFORMATION_BOOTH, collector)
        );
        let lights: Vec<u8> = (1..=6).filter(|&n| card.lights.has(n)).collect();
        assert_eq!(lights, [lit, 6]);
    }
}

#[test]
fn a_printing_the_catalog_lacks_is_refused() {
    let unknown = AttractionPrint(u16::MAX);
    let brings = [Supplement {
        attractions: &[unknown],
        sheets: &[],
    }];
    let decks: [&[(u8, &str)]; 2] = [&[], &[]];
    let table = GameTable::with_supplements(
        Format::constructed(),
        &CARDS,
        &decks,
        &[],
        &[],
        &[],
        &brings,
    );
    assert_eq!(table.err(), Some(TableError::UnknownAttraction(unknown)));
}
