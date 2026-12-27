//! "A permanent other than that creature" ([`Filter::OneOf`] under [`Filter::Not`]): a filter
//! that names particular objects of the resolution, which no characteristic tells apart. And two
//! targets that are compared with each other: "that share no creature types"
//! ([`TargetSpec::sharing_no_creature_type`]).

use vellum_card::definition::{Shape, card};
use vellum_card::effect::build::{destroy, fight, modify, sacrifice_chosen, target, you};
use vellum_card::{
    Amount, CounterKind, Duration, Effect, Filter, Keywords, Modification, Objects, Purpose,
    SpecIx, Subtype, Subtypes, TargetKind, TargetSpec,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const TARGET: Objects = Objects::Target(SpecIx::new(0));

/// "Choose target creature. Sacrifice a creature other than that creature", for no mana.
static OFFERING: CardDef = CardDef {
    name: "Test Offering",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::permanent(CREATURE)])
            .effect(&sacrifice_chosen(
                you(),
                Filter::All(&[CREATURE, Filter::Not(&Filter::OneOf(&TARGET))]),
                1,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static BEAR: CardDef = CardDef {
    name: "Test Bear",
    shape: Shape::Single,
    tokens: &[],
    faces: &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &OFFERING, &BEAR]);

const DECK: &Decklist = &[(30, "Test Land"), (5, "Test Offering"), (5, "Test Bear")];

#[test]
fn a_filter_tells_the_named_object_from_another_with_the_same_name() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let named = g.give(g.me, "Test Bear", Zone::Battlefield);
    let other = g.give(g.me, "Test Bear", Zone::Battlefield);
    // A counter tells the two apart as targets; two equal creatures are offered as one.
    g.s.board()
        .set_counters(named, CounterKind::PlusOne, 1)
        .unwrap();
    let offering = g.give(g.me, "Test Offering", Zone::Hand);
    g.pick(cast(offering));
    g.pick_object(named);
    // Only one creature can be sacrificed, so the player is asked nothing.
    g.pass_both();
    assert_eq!(g.s.object(named).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(other).zone(), Zone::Graveyard);
}

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};
const BODY: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(9),
    has_mana_cost: true,
    ..Face::EMPTY
};
const PAIR: TargetSpec = TargetSpec::exactly(2, TargetKind::Permanent, CREATURE);

/// "Choose two target creatures that share no creature types. Those creatures fight each other."
static DUEL: CardDef = card(
    "Test Duel",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&PAIR.sharing_no_creature_type())
        .effect(&fight(target(), target()))])],
);
/// "Choose two target creatures. Those creatures fight each other."
static BRAWL: CardDef = card(
    "Test Brawl",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&PAIR)
        .effect(&fight(target(), target()))])],
);
static KILL: CardDef = card(
    "Test Kill",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);
/// "Target creature gains all creature types until end of turn."
static SHIFT: CardDef = card(
    "Test Shift",
    &[INSTANT.abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddEveryCreatureType],
            Duration::EndOfTurn,
        ))])],
);
/// "Copy target spell. You may choose new targets for the copy."
static FORK: CardDef = card(
    "Test Fork",
    &[
        INSTANT.abilities(&[Ability::spell().target(&TargetSpec::spell()).effect(
            &Effect::CopySpell {
                spells: target(),
                count: Amount::Fixed(1),
                except: None,
                new_targets: true,
                controller: vellum_card::Players::You,
            },
        )]),
    ],
);
static ELF: CardDef = card("Test Elf", &[BODY.subtypes(Subtypes::of(&[Subtype::Elf]))]);
static ELF_WARRIOR: CardDef = card(
    "Test Elf Warrior",
    &[BODY.subtypes(Subtypes::of(&[Subtype::Elf, Subtype::Warrior]))],
);
static GOBLIN: CardDef = card(
    "Test Goblin",
    &[BODY.subtypes(Subtypes::of(&[Subtype::Goblin]))],
);
static CHANGELING: CardDef = card(
    "Test Changeling",
    &[BODY
        .subtypes(Subtypes::every(Types::CREATURE))
        .keywords(Keywords::CHANGELING)],
);
static TYPELESS: CardDef = card("Test Typeless", &[BODY]);

static PAIR_CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DUEL,
    &BRAWL,
    &KILL,
    &SHIFT,
    &FORK,
    &ELF,
    &ELF_WARRIOR,
    &GOBLIN,
    &CHANGELING,
    &TYPELESS,
]);
const PAIR_DECK: &Decklist = &[
    (30, "Test Land"),
    (2, "Test Duel"),
    (2, "Test Brawl"),
    (2, "Test Kill"),
    (2, "Test Shift"),
    (2, "Test Fork"),
    (3, "Test Elf"),
    (2, "Test Elf Warrior"),
    (3, "Test Goblin"),
    (2, "Test Changeling"),
    (2, "Test Typeless"),
];

/// A game in which the starting player controls `mine`, the other `theirs`, and the starting
/// player holds `spell`.
fn pair_game(spell: &CardDef, mine: &[&CardDef], theirs: &[&CardDef]) -> (Game, Slot, Vec<Slot>) {
    let mut g = Game::with(&PAIR_CARDS, PAIR_DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let mut slots = Vec::new();
    for (player, defs) in [(me, mine), (them, theirs)] {
        for def in defs {
            slots.push(g.give(player, def.name, Zone::Battlefield));
        }
    }
    let spell = g.give(me, spell.name, Zone::Hand);
    (g, spell, slots)
}

fn castable(mine: &[&CardDef], theirs: &[&CardDef]) -> bool {
    let (mut g, spell, _) = pair_game(&DUEL, mine, theirs);
    g.offers_cast(spell)
}

/// Whether each of `slots` is offered in the open decision.
fn offered(g: &mut Game, slots: &[Slot]) -> Vec<bool> {
    let d = g.current();
    (slots.iter())
        .map(|&slot| object_index(&d, slot).is_some() || index_of(&d, Opt::Object(slot)).is_some())
        .collect()
}

fn damage(g: &Game, slots: &[Slot]) -> Vec<i64> {
    (slots.iter())
        .map(|&slot| i64::from(g.s.object(slot).damage()))
        .collect()
}

/// Casts the instant named `name` on `slot` and resolves it.
fn respond(g: &mut Game, name: &str, slot: Slot) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pick_object(slot);
    g.pass_both();
}

/// See CR 601.2c: without two such creatures the spell can't be cast.
#[test]
fn two_creatures_without_a_common_type_are_needed() {
    assert!(castable(&[&ELF], &[&GOBLIN]));
    assert!(castable(&[&ELF, &GOBLIN], &[]), "of one player");
    assert!(!castable(&[&ELF], &[&ELF_WARRIOR]));
    assert!(!castable(&[&ELF], &[]));
    assert!(!castable(&[&ELF], &[&CHANGELING]));
    assert!(!castable(&[&CHANGELING], &[&CHANGELING]));
    assert!(castable(&[&TYPELESS], &[&CHANGELING]));
    assert!(castable(&[&TYPELESS], &[&TYPELESS]));
}

#[test]
fn the_second_target_goes_with_the_first_and_the_two_fight() {
    let (mut g, spell, slots) = pair_game(&DUEL, &[&ELF, &ELF_WARRIOR], &[&GOBLIN, &CHANGELING]);
    g.pick(cast(spell));
    // The changeling goes with none of the others.
    assert_eq!(offered(&mut g, &slots), [true, true, true, false]);
    g.pick_object(slots[2]);
    assert_eq!(offered(&mut g, &slots), [true, true, false, false]);
    g.pick_object(slots[0]);
    g.pass_both();
    assert_eq!(damage(&g, &slots), [2, 0, 2, 0]);
}

/// "If either one of the creatures leaves the battlefield before Rivals' Duel resolves, no damage
/// is dealt to or by the remaining creature."
#[test]
fn a_creature_whose_rival_has_left_does_not_fight() {
    let (mut g, spell, slots) = pair_game(&DUEL, &[&ELF], &[&GOBLIN]);
    g.pick(cast(spell));
    g.pick_object(slots[0]);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(slots[1]);
    }
    respond(&mut g, KILL.name, slots[1]);
    g.pass_both();
    assert_eq!(damage(&g, &slots[..1]), [0]);
}

/// Both targets are illegal once they share a creature type (see CR 608.2b).
#[test]
fn creatures_that_come_to_share_a_type_do_not_fight() {
    let (mut g, spell, slots) = pair_game(&DUEL, &[&ELF], &[&GOBLIN]);
    g.pick(cast(spell));
    g.pick_object(slots[0]);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(slots[1]);
    }
    respond(&mut g, SHIFT.name, slots[0]);
    g.pass_both();
    assert_eq!(damage(&g, &slots), [0, 0]);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
}

/// A copy's first new target needs only some creature to go with it, and its second must go with
/// the first (see CR 707.10c).
#[test]
fn a_copy_gets_new_targets_as_such_a_pair() {
    let (mut g, spell, slots) = pair_game(&DUEL, &[&ELF, &ELF_WARRIOR], &[&GOBLIN, &TYPELESS]);
    g.pick(cast(spell));
    g.pick_object(slots[0]);
    g.pick_object(slots[2]);
    let fork = g.give(g.me, FORK.name, Zone::Hand);
    g.pick(cast(fork));
    g.pass_both();
    assert_eq!(g.current().prompt.purpose, Purpose::Retarget);
    assert_eq!(offered(&mut g, &slots), [true, true, false, true]);
    g.pick(Opt::Object(slots[1]));
    assert_eq!(g.current().prompt.purpose, Purpose::Retarget);
    // The Goblin may stay, and the Elf shares a type with the Elf Warrior.
    assert_eq!(offered(&mut g, &slots), [false, false, true, true]);
    g.pick(Opt::Object(slots[3]));
    g.pass_both();
    assert_eq!(damage(&g, &slots), [0, 2, 0, 2]);
    g.pass_both();
    assert_eq!(damage(&g, &slots), [2, 2, 2, 2]);
}

/// A spell that says nothing of types takes any two, and they still fight each other.
#[test]
fn targets_that_are_not_compared_are_any_two() {
    let (mut g, spell, slots) = pair_game(&BRAWL, &[&ELF], &[&ELF_WARRIOR, &CHANGELING]);
    g.pick(cast(spell));
    assert_eq!(offered(&mut g, &slots), [true; 3]);
    g.pick_object(slots[0]);
    assert_eq!(offered(&mut g, &slots), [false, true, true]);
    g.pick_object(slots[1]);
    g.pass_both();
    assert_eq!(damage(&g, &slots), [2, 2, 0]);
}
