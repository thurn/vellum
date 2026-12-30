//! "Put a creature card from among them onto the battlefield", as the Undercity's last room
//! says of the top ten cards of a library: the choice is among the revealed cards that pass
//! the filter (`Objects::Matching`), never a card of that kind deeper in the library.

use vellum_card::effect::build::{
    choose, creature, matching, nonland, put_into_library, put_onto_battlefield, return_to_hand,
    reveal, sequence, those, top_of_library,
};
use vellum_card::{
    Amount, ChoiceEffect, Effect, LibraryPosition, Objects, Place, Prompt, Purpose, PutOnto,
};

use super::LAND;
use super::cast::{Game, cast};
use super::target_chosen_by_another::{
    Pod, Slot as PodSlot, choose_object, offered as pod_offered,
};
use crate::facade::card::{Ability, CardDef, Face, ManaCost, Players, Types};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, Choice, Decklist, Profile};

/// The top three cards of your library.
static TOP_THREE: Objects = top_of_library(&Players::You, 3);

/// "Reveal the top three cards of your library. Put a creature card from among them onto the
/// battlefield with three +1/+1 counters on it."
static EFFECT: Effect = sequence(&[
    reveal(TOP_THREE),
    choose(
        Players::You,
        matching(&TOP_THREE, creature()),
        Prompt::new(Purpose::Look)
            .most(1)
            .places(Place::Battlefield, Place::None),
    ),
    put_onto_battlefield(&PutOnto {
        objects: those(),
        under: None,
        tapped: false,
        linked: false,
        attacking: None,
        counters: &[(CounterKind::PlusOne, Amount::Fixed(3))],
        changed: &[],
        attacking_if: None,
        counters_if: None,
    }),
]);

/// A sorcery of {W} with [`EFFECT`].
static THRONE: CardDef = CardDef {
    name: "Test Throne",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(0, [1, 0, 0, 0, 0, 0]),
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&EFFECT)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A 2/2 creature with no abilities.
static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A 3/3 creature, a different card from the bear, so a pick never takes one for the other
/// (identical cards are one answer).
static WOLF: CardDef = CardDef {
    name: "Test Wolf",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// A 4/4 creature, below the revealed cards.
static GIANT: CardDef = CardDef {
    name: "Test Giant",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(4),
        toughness: Some(4),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

/// "Them": the cards revealed that are still in your library.
const REVEALED: Objects = Objects::RevealedBy(&Players::You);

/// "Reveal the top ten cards of your library. Starting with the next opponent in turn order,
/// each opponent chooses a different nonland card from among them. Put the chosen cards into
/// your hand and the rest on the bottom of your library in a random order."
static INSIGHTS: CardDef = CardDef {
    name: "Test Insights",
    shape: vellum_card::definition::Shape::Single,
    tokens: &[],
    faces: &[Face {
        cost: ManaCost::new(0, [0; 6]),
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&sequence(&[
            reveal(top_of_library(&Players::You, 10)),
            Effect::Choice(ChoiceEffect::DistinctByOpponentsAmong {
                among: REVEALED,
                filter: &nonland(),
            }),
            return_to_hand(those()),
            put_into_library(REVEALED, LibraryPosition::BottomRandom),
        ]))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &THRONE, &BEAR, &WOLF, &GIANT, &INSIGHTS]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Throne"),
    (2, "Test Bear"),
    (2, "Test Wolf"),
    (4, "Test Giant"),
    (2, "Test Insights"),
];

/// A game in `me`'s precombat main phase with `top` on top of their library, the first named
/// on top, and the throne cast with their one land and passed by both players. Returns the
/// game and the slots of the cards named.
fn thrown(top: &[&str]) -> (Game, Vec<Slot>) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, THRONE.name, Zone::Hand);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let mut placed: Vec<Slot> = top.iter().rev().map(|name| g.on_top(g.me, name)).collect();
    placed.reverse();
    g.pick(cast(spell));
    g.pass_both();
    (g, placed)
}

/// The objects the open decision offers.
fn offered(g: &mut Game) -> Vec<Slot> {
    let d = g.current();
    (0..d.len() as u16)
        .filter_map(|i| d.candidates.object(Choice(i)))
        .collect()
}

/// The creature cards among the top three are offered, and neither the land among them nor
/// the creature card just below them is.
#[test]
fn only_a_revealed_card_that_passes_the_filter_can_be_chosen() {
    let (mut g, placed) = thrown(&[BEAR.name, LAND.name, WOLF.name, GIANT.name]);
    let [first, land, third, below] = placed[..] else {
        unreachable!()
    };
    let mut choices = offered(&mut g);
    choices.sort_unstable();
    let mut expected = vec![first, third];
    expected.sort_unstable();
    assert_eq!(choices, expected, "not {land} or {below}");
    g.pick_object(third);
    assert_eq!(g.s.object(third).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(third, CounterKind::PlusOne), 3);
    for slot in [first, land, below] {
        assert_eq!(g.s.object(slot).zone(), Zone::Library);
    }
}

/// With no creature card among the revealed cards, nothing is put onto the battlefield, though
/// a creature card is just below them.
#[test]
fn a_creature_card_below_the_revealed_cards_is_never_put_onto_the_battlefield() {
    let (g, placed) = thrown(&[LAND.name, LAND.name, LAND.name, GIANT.name]);
    let below = placed[3];
    assert_eq!(g.s.object(below).zone(), Zone::Library);
    assert!(
        g.s.battlefield()
            .iter()
            .all(|&slot| g.s.definition_name(&g.t, slot) != GIANT.name),
        "no creature entered"
    );
}

/// A game of P0 and three opponents in which `nonland` and then lands are the top ten cards of
/// P0's library, and P0 casts the test Insights.
fn insights(nonland: &[&str]) -> (Pod, Vec<PodSlot>) {
    let mut g = Pod::of(&CARDS, DECK, 4);
    for _ in nonland.len()..10 {
        g.give(Seat::P0, LAND.name, Zone::Library);
    }
    let named = nonland
        .iter()
        .map(|name| g.give(Seat::P0, name, Zone::Library))
        .collect();
    g.cast(Seat::P0, INSIGHTS.name);
    (g, named)
}

/// Each opponent from the caster's left chooses a card nobody has chosen, and the chosen cards
/// go to the caster's hand while the fourth stays in the library.
#[test]
fn each_opponent_in_turn_order_chooses_a_different_revealed_card() {
    let (mut g, cards) = insights(&[BEAR.name, WOLF.name, GIANT.name, THRONE.name]);
    for (seat, pick) in [(Seat::P1, 2), (Seat::P2, 0)] {
        let d = g.settle();
        assert_eq!(d.player, seat);
        choose_object(&mut g, &d, cards[pick]);
    }
    let d = g.settle();
    assert_eq!(d.player, Seat::P3);
    assert!(!pod_offered(&d).contains(&cards[2]));
    assert!(!pod_offered(&d).contains(&cards[0]));
    choose_object(&mut g, &d, cards[1]);
    g.settle();
    let zones: Vec<Zone> = cards.iter().map(|&slot| g.s.object(slot).zone()).collect();
    assert_eq!(zones, [Zone::Hand, Zone::Hand, Zone::Hand, Zone::Library]);
}

/// With fewer nonland cards than opponents, all of them are chosen.
#[test]
fn with_fewer_nonland_cards_than_opponents_all_are_chosen() {
    let (mut g, cards) = insights(&[BEAR.name, WOLF.name]);
    let d = g.settle();
    assert_eq!(d.player, Seat::P1);
    choose_object(&mut g, &d, cards[1]);
    g.settle();
    let zones: Vec<Zone> = cards.iter().map(|&slot| g.s.object(slot).zone()).collect();
    assert_eq!(zones, [Zone::Hand, Zone::Hand]);
}
