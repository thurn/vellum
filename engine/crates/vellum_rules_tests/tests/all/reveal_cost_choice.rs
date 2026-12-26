//! "As an additional cost to cast this spell, reveal a Giant card from your hand or pay {2}": a
//! reveal as one alternative of a choice of costs. To reveal a card is to show it to all players
//! ([CR 701.20a]), and it stays where it was.
//!
//! [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a

use vellum_card::prelude::*;
use vellum_card::{CostPart, SubtypeWords};

use super::LAND;
use super::cast::Game;
use crate::facade::card::Purpose;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile, Slot};

const fn giant(cost: u8) -> Face {
    Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Giant])),
        cost: ManaCost::generic(cost),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// Two different Giants, too dear to cast.
static HILL: CardDef = card("Test Hill Giant", &[giant(9)]);
static STONE: CardDef = card("Test Stone Giant", &[giant(8)]);

/// A {1} Giant: "As an additional cost to cast this spell, reveal a Giant card from your hand or
/// pay {2}."
static SEER: CardDef = card(
    "Test Giant Seer",
    &[Face {
        additional_cost: &[CostPart::OneOf(&[
            Cost::of_parts(&[CostPart::reveal(Filter::Subtype(Subtype::Giant))]),
            Cost::mana(ManaCost::generic(2)),
        ])],
        ..giant(1)
    }],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &HILL, &STONE, &SEER]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Hill Giant"),
    (2, "Test Stone Giant"),
    (2, "Test Giant Seer"),
];

/// A game at its starting player's main phase with `lands` untapped lands of theirs.
fn game(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for _ in 0..lands {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    g
}

/// A card put into the starting player's hand that the opponent has not seen.
fn hidden(g: &mut Game, name: &str) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.s.forget(g.them, slot);
    slot
}

fn cast(slot: Slot) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    }
}

fn untapped_lands(g: &Game) -> usize {
    super::fixture_slots(g.s.zone(crate::facade::state::ZoneKey::Of(g.me, Zone::Battlefield)))
        .filter(|&slot| {
            g.s.definition_name(&g.t, slot) == LAND.name && !g.s.object(slot).is_tapped()
        })
        .count()
}

/// Casts the Seer with mana and a Giant for either alternative, and answers the choice of costs.
fn choose(g: &mut Game, spell: Slot, alternative: u8) {
    g.pick(cast(spell));
    let d = g.decide();
    assert_eq!(
        (d.kind, d.prompt.purpose, d.len()),
        (DecisionKind::Mode, Purpose::CostChoice, 2)
    );
    g.pick(Opt::Number(alternative));
}

/// Only Giant cards in hand are offered, never the Giant spell itself. The one picked is shown to
/// the opponent and stays in the hand, every other card stays hidden, and no {2} is paid.
#[test]
fn revealing_shows_only_the_giant_picked() {
    let mut g = game(3);
    let them = g.them;
    let hill = hidden(&mut g, HILL.name);
    let stone = hidden(&mut g, STONE.name);
    let land = hidden(&mut g, LAND.name);
    let spell = hidden(&mut g, SEER.name);
    choose(&mut g, spell, 0);
    let d = g.decide();
    assert_eq!(
        (d.kind, d.prompt.purpose),
        (DecisionKind::ChooseObject, Purpose::Choose)
    );
    let offered: Vec<Slot> = d.object_candidates().collect();
    assert_eq!(offered.len(), 2, "{d:?}");
    assert!(offered.contains(&hill) && offered.contains(&stone));
    g.pick_object(stone);
    assert!(g.s.knows(them, stone));
    assert!(!g.s.knows(them, hill));
    assert!(!g.s.knows(them, land));
    assert_eq!(g.s.object(stone).zone(), Zone::Hand);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(untapped_lands(&g), 2);
}

/// Paying {2} instead reveals nothing.
#[test]
fn paying_the_mana_reveals_nothing() {
    let mut g = game(3);
    let them = g.them;
    let hill = hidden(&mut g, HILL.name);
    let spell = hidden(&mut g, SEER.name);
    choose(&mut g, spell, 1);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert!(!g.s.knows(them, hill));
    assert_eq!(untapped_lands(&g), 0);
}

/// The spell can't reveal itself (see CR 601.2a): with no other Giant card the {2} is paid
/// without asking, and without the mana for it the spell is not offered.
#[test]
fn a_giant_spell_cannot_reveal_itself() {
    let mut g = game(3);
    let spell = g.give(g.me, SEER.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(untapped_lands(&g), 0);

    let mut g = game(2);
    let spell = g.give(g.me, SEER.name, Zone::Hand);
    assert!(!g.offers_cast(spell));
}

/// With no mana for {2} more, the only Giant card is revealed without asking.
#[test]
fn no_spare_mana_reveals_without_asking() {
    let mut g = game(1);
    let them = g.them;
    let hill = hidden(&mut g, HILL.name);
    let spell = g.give(g.me, SEER.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.object(hill).zone(), Zone::Hand);
    assert!(g.s.knows(them, hill));
}
