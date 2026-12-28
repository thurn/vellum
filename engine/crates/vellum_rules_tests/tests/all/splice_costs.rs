//! Splice costs that are not mana ([CR 702.47a]): "you pay [cost] as an additional cost to cast
//! that spell." With test-only cards.
//!
//! [CR 702.47a]: https://yawgatog.com/resources/magic-rules/#R70247a

use vellum_card::prelude::{Ability, CardDef, Face, Types, gain_life, you};
use vellum_card::{
    Cost, CostPart, Filter, ManaColor, ManaSet, Subtype, SubtypeWord, SubtypeWords, Subtypes, mana,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::Purpose;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

static ARCANE: Filter = Filter::SubtypeWord(SubtypeWord::new(Subtype::Arcane));
const ARCANE_TYPE: SubtypeWords = SubtypeWords::new(Subtypes::of(&[Subtype::Arcane]));

/// {W} Instant — Arcane: "You gain 1 life."
static HOST: CardDef = vellum_card::card(
    "Test Host",
    &[Face {
        cost: mana("{W}"),
        types: Types::INSTANT,
        subtypes: ARCANE_TYPE,
        abilities: &[Ability::spell().effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Splice onto Arcane—Sacrifice two Plains."
static SACRIFICES: CardDef = vellum_card::card(
    "Test Splice Sacrifices",
    &[Face {
        cost: mana("{W}"),
        types: Types::INSTANT,
        subtypes: ARCANE_TYPE,
        abilities: &[
            Ability::spell().effect(&gain_life(you(), 1)),
            Ability::splice_onto_cost(
                &ARCANE,
                Cost::of_parts(&[CostPart::sacrifice_n(Filter::Subtype(Subtype::Plains), 2)]),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Splice onto Arcane—An opponent gains 5 life."
static GIVES: CardDef = vellum_card::card(
    "Test Splice Gives",
    &[Face {
        cost: mana("{W}"),
        types: Types::INSTANT,
        subtypes: ARCANE_TYPE,
        abilities: &[
            Ability::spell().effect(&gain_life(you(), 1)),
            Ability::splice_onto_cost(&ARCANE, Cost::of_parts(&[CostPart::OpponentGainsLife(5)])),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Splice onto Arcane—Tap an untapped creature you control."
static TAPS: CardDef = vellum_card::card(
    "Test Splice Taps",
    &[Face {
        cost: mana("{W}"),
        types: Types::INSTANT,
        subtypes: ARCANE_TYPE,
        abilities: &[
            Ability::spell().effect(&gain_life(you(), 1)),
            Ability::splice_onto_cost(
                &ARCANE,
                Cost::of_parts(&[CostPart::tap_n(Filter::Types(Types::CREATURE), 1)]),
            ),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 1/1 creature with "{T}: Add {W}".
static MANA_CREATURE: CardDef = vellum_card::card(
    "Test Mana Creature",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::White))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable =
    CardTable::new(&[&LAND, &HOST, &SACRIFICES, &GIVES, &TAPS, &MANA_CREATURE]);

const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Host"),
    (4, "Test Splice Sacrifices"),
    (4, "Test Splice Gives"),
    (4, "Test Splice Taps"),
    (4, "Test Mana Creature"),
];

fn setup(lands: usize) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    g
}

/// Casts the card in `slot` and splices each of `splices` onto it, then ends the splicing if it
/// is still asked.
fn splice(g: &mut Game, slot: Slot, splices: &[Slot]) {
    g.pick(cast(slot));
    for &card in splices {
        g.pick(Opt::Object(card));
    }
    if g.current().prompt.purpose == Purpose::Splice {
        g.pick(Opt::Done);
    }
}

#[test]
fn a_life_cost_is_paid_beside_a_sacrifice_cost() {
    let mut g = setup(3);
    let (me, them) = (g.me, g.them);
    let host = g.give(me, HOST.name, Zone::Hand);
    let sacrifices = g.give(me, SACRIFICES.name, Zone::Hand);
    let gives = g.give(me, GIVES.name, Zone::Hand);
    splice(&mut g, host, &[sacrifices, gives]);
    // Two of the three Plains are chosen for the sacrifice, which is paid before the life.
    while g.current().prompt.purpose == Purpose::Sacrifice {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.player(them).life(), 25);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 23);
    assert_eq!(
        g.s.zone(crate::facade::state::ZoneKey::Of(me, Zone::Graveyard))
            .count(),
        3
    );
}

#[test]
fn two_sacrifice_costs_need_four_permanents() {
    let mut g = setup(3);
    let me = g.me;
    let host = g.give(me, HOST.name, Zone::Hand);
    let first = g.give(me, SACRIFICES.name, Zone::Hand);
    g.give(me, SACRIFICES.name, Zone::Hand);
    g.pick(cast(host));
    g.pick(Opt::Object(first));
    assert_ne!(g.current().prompt.purpose, Purpose::Splice);
}

#[test]
fn a_mana_creature_that_the_splice_taps_is_not_tapped_for_mana() {
    let mut g = setup(1);
    let me = g.me;
    let creature = g.give(me, MANA_CREATURE.name, Zone::Battlefield);
    let host = g.give(me, HOST.name, Zone::Hand);
    let taps = g.give(me, TAPS.name, Zone::Hand);
    splice(&mut g, host, &[taps]);
    assert!(g.s.object(creature).is_tapped());
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 22);
}

#[test]
fn a_creature_needed_for_mana_cant_also_pay_the_splice() {
    let mut g = setup(0);
    let me = g.me;
    g.give(me, MANA_CREATURE.name, Zone::Battlefield);
    let host = g.give(me, HOST.name, Zone::Hand);
    g.give(me, TAPS.name, Zone::Hand);
    g.pick(cast(host));
    assert_ne!(g.current().prompt.purpose, Purpose::Splice);
}
