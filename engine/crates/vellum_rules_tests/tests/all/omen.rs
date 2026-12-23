//! Omen cards, with a test-only card: what a resolved Omen and its copy do to a library.
//!
//! Implements: none. Exercises CR 721.3 (omen cards).

use vellum_card::definition::{Shape, card_with_shape};
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::{Castings, FaceIx};
use crate::facade::{CardTable, Opt, Profile};

const WYRM: &str = "Test Wyrm";

/// A 2/2 whose Omen is an instant that does nothing.
static CARD: CardDef = card_with_shape(
    WYRM,
    Shape::Omen,
    &[
        Face {
            types: Types::CREATURE,
            power: Some(2),
            toughness: Some(2),
            has_mana_cost: true,
            ..Face::EMPTY
        },
        Face {
            types: Types::INSTANT,
            has_mana_cost: true,
            ..Face::EMPTY.named("Test Portent")
        },
    ],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &CARD]);

/// Shuffling the resolved Omen away randomizes the whole library, so the library's order
/// differs between two games that differ only in how often a library was shuffled, and nobody
/// can cast the card again as they could an Adventure's.
#[test]
fn a_resolved_omen_is_in_the_shuffled_library_and_cannot_be_cast_again() {
    let mut g = Game::with(&CARDS, &[(30, "Test Land"), (1, WYRM)], Profile::EXACT);
    let card = g.give(g.me, WYRM, Zone::Hand);
    let omen = Opt::Cast {
        slot: card,
        face: FaceIx::BACK,
        costs: Castings::NONE,
    };
    let before = g.s.library(g.me).to_vec();
    g.pick(omen);
    g.pass_both();
    assert_eq!(g.s.object(card).zone(), Zone::Library);
    let after: Vec<_> = (g.s.library(g.me).iter().copied())
        .filter(|&slot| slot != card)
        .collect();
    assert_eq!(after.len(), before.len());
    assert_ne!(after, before, "the library was shuffled");
    let d = g.current();
    assert!(index_of(&d, omen).is_none());
    assert!(index_of(&d, super::cast::cast(card)).is_none());
}
