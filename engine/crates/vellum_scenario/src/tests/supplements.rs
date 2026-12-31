//! Scenarios whose players bring an Attraction deck and sticker sheets.

use vellum_card::{
    AttractionCard, AttractionPrint, CardDef, Face, Lights, SheetId, Supplement, Types, card,
};
use vellum_engine::{CardTable, Large};
use vellum_scenario::{P0, P1, Scenario, position, position_in, to_json};

use super::{ISLAND, LAND};

static RIDE: CardDef = card(
    "Test Ride",
    &[Face {
        types: Types::ARTIFACT,
        ..Face::EMPTY
    }],
);

/// Four printings of one Attraction, each lit up on its own number and on 6.
static PRINTINGS: &[AttractionCard] = &[
    printing("1a", 0b10_0010),
    printing("1b", 0b10_0100),
    printing("1c", 0b10_1000),
    printing("1d", 0b11_0000),
];

const fn printing(number: &'static str, lights: u8) -> AttractionCard {
    AttractionCard {
        name: "Test Ride",
        set: "tst",
        number,
        lights: Lights::from_mask(lights),
    }
}

static CARDS: CardTable = CardTable::new(&[&LAND, &ISLAND, &RIDE]).with_attractions(PRINTINGS);

const PLAIN: Scenario = Scenario::new("no supplements");

/// Two printings out of catalog order, and one sheet opened twice for a limited pool.
const SUPPLIED: Scenario = Scenario::new("two printings and a repeated insert")
    .attractions(P0, &[AttractionPrint(3), AttractionPrint(0)])
    .sticker_sheets(P0, &[SheetId::new(7), SheetId::new(7)]);

#[test]
fn a_fixture_keeps_exact_supplements_in_order_and_out_of_the_library() {
    let [first, second] = [P0, P1].map(|seat| SUPPLIED.setup.players()[seat.index()]);
    assert_eq!(
        first.supplement,
        Supplement {
            attractions: &[AttractionPrint(3), AttractionPrint(0)],
            sheets: &[SheetId::new(7), SheetId::new(7)],
        }
    );
    assert_eq!(second.supplement, Supplement::NONE);

    let (table, state) = position_in::<Large>(&CARDS, &SUPPLIED).unwrap();
    let deck: Vec<_> = (state.attraction_deck(P0).iter())
        .map(|&slot| state.attraction_lights(&table, slot).mask())
        .collect();
    assert_eq!(
        deck,
        [0b11_0000, 0b10_0010],
        "the exact printings, the first on top"
    );
    assert!(state.attraction_deck(P1).is_empty());
    let (plain_table, plain) = position(&CARDS, &PLAIN).unwrap();
    for seat in [P0, P1] {
        assert_eq!(table.deck_len(seat), plain_table.deck_len(seat), "{seat:?}");
        assert_eq!(state.library(seat).len(), plain.library(seat).len());
    }

    let dumped = |scenario: &'static Scenario| {
        to_json(&CARDS, &[("fixture", std::slice::from_ref(scenario))])
    };
    let json = dumped(&SUPPLIED);
    assert!(json.contains("\"supplement\""), "{json}");
    assert!(!dumped(&PLAIN).contains("\"supplement\""));
}

#[test]
fn only_a_printed_sheet_has_an_id() {
    assert_eq!(SheetId::try_new(0), None);
    assert_eq!(SheetId::try_new(49), None);
    assert_eq!(SheetId::try_new(48).map(SheetId::number), Some(48));
}
