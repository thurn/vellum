//! Scenarios whose players bring an Attraction deck and sticker sheets.

use vellum_card::{AttractionPrint, SheetId, Supplement};
use vellum_engine::CardTable;
use vellum_scenario::{P0, P1, Scenario, position, to_json};

use super::{ISLAND, LAND};

static CARDS: CardTable = CardTable::new(&[&LAND, &ISLAND]);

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

    let (table, state) = position(&CARDS, &SUPPLIED).unwrap();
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
