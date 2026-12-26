//! "Morph—Reveal a white card in your hand": a morph cost paid by showing a card ([CR 702.37e]).
//! The card shown stays in its owner's hand ([CR 701.20a]).
//!
//! [CR 702.37e]: https://yawgatog.com/resources/magic-rules/#R70237e
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a

use vellum_card::CostPart;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, index_of};
use crate::facade::card::Purpose;
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

const fn creature(symbols: [u8; 6], colors: Colors) -> Face {
    Face {
        types: Types::CREATURE,
        cost: ManaCost::new(3, symbols),
        colors,
        power: Some(2),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// A white creature with "Morph—Reveal a white card in your hand."
static ROOST: CardDef = card(
    "Test Roost",
    &[Face {
        casting: &[CastingOption::Morph(Cost::part(&CostPart::reveal(
            Filter::Colors(Colors::WHITE),
        )))],
        ..creature([1, 0, 0, 0, 0, 0], Colors::WHITE)
    }],
);
static WHITE: CardDef = card("Test White", &[creature([1, 0, 0, 0, 0, 0], Colors::WHITE)]);
static GOLD: CardDef = card(
    "Test White and Blue",
    &[creature(
        [1, 1, 0, 0, 0, 0],
        Colors::WHITE.union(Colors::BLUE),
    )],
);
static RED: CardDef = card("Test Red", &[creature([0, 0, 0, 1, 0, 0], Colors::RED)]);

static CARDS: CardTable = CardTable::new(&[&LAND, &ROOST, &WHITE, &GOLD, &RED]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Roost"),
    (2, "Test White"),
    (2, "Test White and Blue"),
    (2, "Test Red"),
];

/// A game at its starting player's main phase, with the Roost face down on their side and no
/// lands, so nothing but the reveal can pay for it.
fn game() -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, ROOST.name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Morphed).unwrap();
    (g, slot)
}

/// A card put into the starting player's hand that the opponent has not seen.
fn hidden(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.s.forget(g.them, slot);
    slot
}

fn offers_turning_up(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority);
    index_of(&d, Opt::TurnFaceUp(slot)).is_some()
}

/// Every white card in hand is offered, one of two colors included, and nothing else. The one
/// picked is shown to the opponent and stays in the hand, and the others stay hidden.
#[test]
fn turning_up_shows_only_the_white_card_picked() {
    let (mut g, roost) = game();
    let them = g.them;
    let white = hidden(&mut g, WHITE.name);
    let gold = hidden(&mut g, GOLD.name);
    let red = hidden(&mut g, RED.name);
    g.pick(Opt::TurnFaceUp(roost));
    let d = g.decide();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::ChooseObject, Purpose::Choose)
    );
    let offered: Vec<Slot> = d.object_candidates().collect();
    assert_eq!(offered.len(), 2, "{d:?}");
    assert!(offered.contains(&white) && offered.contains(&gold));
    // Nothing is shown before the choice is made.
    assert!(!g.s.knows(them, white) && !g.s.knows(them, gold));
    assert!(g.s.object(roost).face().is_face_down());
    g.pick_object(gold);
    assert!(g.s.knows(them, gold));
    assert!(!g.s.knows(them, white) && !g.s.knows(them, red));
    assert_eq!(g.s.object(gold).zone(), Zone::Hand);
    assert_eq!(g.s.object(roost).face(), FaceIx::FRONT);
}

/// With an empty hand, or no white card in it, the special action is not offered. The face-down
/// permanent is itself white face up, and is not a card in hand.
#[test]
fn without_a_white_card_in_hand_it_cannot_be_turned_up() {
    let (mut g, roost) = game();
    assert!(!offers_turning_up(&mut g, roost));
    let (mut g, roost) = game();
    hidden(&mut g, RED.name);
    assert!(!offers_turning_up(&mut g, roost));
    hidden(&mut g, WHITE.name);
    assert!(offers_turning_up(&mut g, roost));
}

/// Only its controller may turn it up, with a card of their own hand.
#[test]
fn an_opponents_white_card_does_not_pay() {
    let (mut g, roost) = game();
    let them = g.them;
    g.give(them, WHITE.name, Zone::Hand);
    assert!(!offers_turning_up(&mut g, roost));
}
