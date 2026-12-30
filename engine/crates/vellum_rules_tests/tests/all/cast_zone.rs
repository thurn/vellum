//! "If you cast it from your hand" ([`Condition::CastFrom`]): a replacement of how a permanent
//! enters reads the zone its spell was cast from ([CR 601.2a]): "a player first moves that
//! card (or that copy of a card) from where it is to the stack." The permanent remembers the
//! zone too, and one that was not cast remembers none.
//!
//! [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a

use vellum_card::definition::Shape;
use vellum_card::effect::build::{draw, may_cast_free, shuffle_then_reveal_one, target, you};
use vellum_card::{
    Amount, Condition, CounterKind, Filter, Objects, Replacement, TargetSpec, Trigger,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::state::{Zone, ZoneKey};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Profile};

const FROM_HAND: Condition = Condition::CastFrom(Objects::This, Zone::Hand);

/// "This creature enters with two -1/-1 counters on it if you cast it from your hand. When this
/// creature enters, if you cast it from your hand, draw a card." A 4/4 for no mana.
static TOY: CardDef = CardDef {
    name: "Test Toy",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        abilities: &[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::MinusOne,
                &Amount::Fixed(2),
            ))
            .only_if(&FROM_HAND),
            Ability::triggered(&Trigger::ENTERS)
                .only_if(&FROM_HAND)
                .effect(&draw(you(), 1)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "You may cast target creature card from your graveyard without paying its mana cost."
static RECALL: CardDef = CardDef {
    name: "Test Recall",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::graveyard_card(Filter::Types(Types::CREATURE))])
            .effect(&may_cast_free(you(), target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Each player shuffles all creatures they own into their library. Each player who shuffled a
/// nontoken creature into their library this way reveals until a creature card ..."
static COLLIDE: CardDef = CardDef {
    name: "Test Collide",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&shuffle_then_reveal_one(
            &Filter::Types(Types::CREATURE),
            Filter::Types(Types::CREATURE),
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &TOY, &RECALL, &COLLIDE]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (5, "Test Toy"),
    (5, "Test Recall"),
    (1, "Test Collide"),
];

/// The -1/-1 counters on the permanent in `slot`.
fn shrunk(g: &Game, slot: Slot) -> u8 {
    g.s.counters_of(slot, CounterKind::MinusOne)
}

/// The number of cards in the starting player's hand.
fn hand(g: &Game) -> u32 {
    g.s.zone(ZoneKey::Of(g.me, Zone::Hand)).count()
}

/// Lets everything on the stack resolve, accepting whatever a resolution offers.
fn resolve_all(g: &mut Game) {
    while !g.s.stack().is_empty() {
        if g.current().kind == DecisionKind::Priority {
            g.pass_both();
        } else {
            let last = g.current().len() - 1;
            g.choose(Choice::at(last));
        }
    }
}

#[test]
fn a_permanent_cast_from_a_hand_knows_it_as_it_enters_and_afterwards() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let toy = g.give(g.me, "Test Toy", Zone::Hand);
    g.pick(cast(toy));
    assert_eq!(hand(&g), 0);
    resolve_all(&mut g);
    assert_eq!(g.s.object(toy).zone(), Zone::Battlefield);
    assert_eq!(shrunk(&g, toy), 2);
    assert_eq!(hand(&g), 1, "the enters trigger drew a card");
    assert_eq!(g.s.cast_from(toy), Some(Zone::Hand));
}

#[test]
fn a_permanent_cast_from_a_graveyard_was_not_cast_from_a_hand() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let toy = g.give(g.me, "Test Toy", Zone::Graveyard);
    let recall = g.give(g.me, "Test Recall", Zone::Hand);
    g.pick(cast(recall));
    resolve_all(&mut g);
    assert_eq!(g.s.object(toy).zone(), Zone::Battlefield);
    assert_eq!(shrunk(&g, toy), 0);
    assert_eq!(hand(&g), 0);
    assert_eq!(g.s.cast_from(toy), Some(Zone::Graveyard));
}

/// The creature the reveal puts onto the battlefield comes from a library, so it was not cast
/// from a hand and enters without counters.
#[test]
fn a_permanent_put_from_a_library_after_a_shuffle_was_not_cast_from_a_hand() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let toy = g.give(g.me, "Test Toy", Zone::Battlefield);
    let collide = g.give(g.me, "Test Collide", Zone::Hand);
    g.pick(cast(collide));
    resolve_all(&mut g);
    let entered: Vec<Slot> = g.s.battlefield().to_vec();
    assert_eq!(entered.len(), 1, "one creature was revealed for {toy:?}");
    assert_eq!(shrunk(&g, entered[0]), 0);
    assert_eq!(g.s.cast_from(entered[0]), None);
    assert_eq!(hand(&g), 0);
}
