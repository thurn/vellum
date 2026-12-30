//! Paying one mana at a time a cost whose colored symbols colorless mana may pay
//! ([`ManaCost::paid_with_colorless`], see CR 609.4b).

use super::LAND;
use super::cast::Game;
use crate::facade::bitboard::Bitboard;
use crate::facade::card::{Ability, CardDef, Face, ManaColor, ManaCost, ManaSet, Types, mana};
use crate::facade::mana::{self as payment, Paying};
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Decklist, Profile};

/// "{T}: Add {C}."
static COLORLESS_LAND: CardDef = vellum_card::card(
    "Test Colorless Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &COLORLESS_LAND]);

const DECK: &Decklist = &[(20, LAND.name), (20, COLORLESS_LAND.name)];

/// Pays `cost` from a land that makes {W} and one that makes {C}, taking the option at `first`
/// for the first mana. Whether it was paid.
fn pays(cost: ManaCost, first: usize) -> bool {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.give(me, LAND.name, Zone::Battlefield);
    g.give(me, COLORLESS_LAND.name, Zone::Battlefield);
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    let payable = payment::payable(&g.s, &g.t, me, cost, Bitboard::EMPTY, Paying::NOTHING).unwrap();
    let mut left = cost;
    let mut pick = first;
    while !left.is_zero() {
        let options =
            payment::manual_options(&g.s, &g.t, me, left, Bitboard::EMPTY, Paying::NOTHING)
                .unwrap();
        assert_eq!(options.is_empty(), !payable, "{left:?} of {cost:?}");
        if options.is_empty() {
            return false;
        }
        let option = options.as_slice()[pick.min(options.len() - 1)];
        let sink = &mut Sink::off();
        (left, _) =
            payment::manual_pay(&mut g.s, &g.t, sink, me, left, option, Paying::NOTHING).unwrap();
        pick = 0;
        crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut Sink::off()).unwrap();
    }
    true
}

/// Whichever land is tapped first, the colorless mana pays the symbol that the white mana can't,
/// so the rest of the cost stays payable.
#[test]
fn colorless_mana_pays_the_symbol_that_leaves_the_rest_payable() {
    for cost in [
        "{W}{U}",
        "{U}{W}",
        "{W}{B}",
        "{W/B}{U}",
        "{U/R}{W/B}",
        "{2/B}{W}",
        "{1}{G}",
        "{C}{W}",
    ] {
        for first in [0, 1] {
            assert!(pays(mana(cost).paid_with_colorless(), first), "{cost}");
        }
    }
    for cost in ["{U}{U}", "{C}{U}", "{U/R}{B/G}"] {
        assert!(!pays(mana(cost).paid_with_colorless(), 0), "{cost}");
    }
    assert!(
        !pays(mana("{W}{U}"), 0),
        "a cost that only colored mana pays"
    );
}

/// {C/W} takes one white or one colorless mana. CR 107.4e: "Each one represents a cost that can be
/// paid in one of two ways, as represented by the two halves of the symbol." Whichever land is
/// tapped first, the rest of the cost stays payable.
#[test]
fn a_colorless_hybrid_symbol_takes_its_color_or_colorless_mana() {
    for cost in [
        "{C/W}",
        "{C/U}",
        "{C/W}{C/W}",
        "{C/W}{C/U}",
        "{C/U}{C/W}",
        "{C/W}{C}",
        "{C/W}{W}",
        "{1}{C/U}",
    ] {
        for first in [0, 1] {
            assert!(pays(mana(cost), first), "{cost}");
        }
    }
    for cost in ["{C/U}{C/U}", "{C/U}{C/B}", "{C/U}{C}", "{C/W}{U}"] {
        assert!(!pays(mana(cost), 0), "{cost}");
    }
}
