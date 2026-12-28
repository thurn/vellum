//! Assimilate (CR 701.72): a permanent changes hands, gets a +1/+1 counter and becomes a Borg
//! artifact creature, and a card in another zone enters that way.

use vellum_card::Subject;
use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Decklist, Profile};

static ANY_PERMANENT: TargetSpec = TargetSpec::permanent(Filter::Any);
static ASSIMILATE: CardDef = card(
    "Test Assimilate",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell()
            .target(&ANY_PERMANENT)
            .effect(&assimilate(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Assimilate all creatures your opponents control": gaining control of them changes which
/// creatures those words describe.
static ASSIMILATE_ALL: CardDef = card(
    "Test Assimilate All",
    &[Face {
        types: Types::SORCERY,
        abilities: &[
            Ability::spell().effect(&assimilate(permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])))),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Assimilate all cards from all graveyards", among which is an instant.
static ASSIMILATE_GRAVEYARDS: CardDef = card(
    "Test Assimilate Graveyards",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&assimilate(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static ZOMBIE: CardDef = card(
    "Test Zombie",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Zombie]))],
);
static SWORD: CardDef = card(
    "Test Sword",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .subtypes(Subtypes::of(&[Subtype::Equipment]))],
);
static KILL: CardDef = card(
    "Test Kill",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&ANY_PERMANENT)
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Whenever an artifact Borg with a +1/+1 counter on it enters, you gain 3 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Subtype(Subtype::Borg),
                with_counter(CounterKind::PlusOne),
            ])),
        ))
        .effect(&gain_life(you(), 3))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ASSIMILATE,
    &ASSIMILATE_ALL,
    &ASSIMILATE_GRAVEYARDS,
    &ZOMBIE,
    &SWORD,
    &KILL,
    &WATCHER,
]);
const DECK: &Decklist = &[
    (24, "Test Land"),
    (2, "Test Assimilate"),
    (1, "Test Assimilate All"),
    (1, "Test Assimilate Graveyards"),
    (4, "Test Zombie"),
    (2, "Test Sword"),
    (2, "Test Kill"),
    (1, "Test Watcher"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the card named `name` from hand and resolves it, choosing `target` if asked.
fn resolve(g: &mut Game, name: &str, target: Option<Slot>) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(target);
    }
    g.pass_both();
}

/// Fails unless `slot` is my Borg artifact creature with one +1/+1 counter and this size.
#[track_caller]
fn assert_assimilated(g: &Game, slot: Slot, size: i8) {
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(slot), g.me);
    assert_eq!(g.s.counters_of(slot, CounterKind::PlusOne), 1);
    let types = g.s.types(&g.t, slot);
    assert!(types.contains(Types::ARTIFACT.union(Types::CREATURE)));
    assert!(g.s.has_subtype(&g.t, slot, Subtype::Borg));
    let pt = (g.s.power(&g.t, slot), g.s.toughness(&g.t, slot));
    assert_eq!(pt, (size, size));
}

#[test]
fn an_opponents_creature_becomes_my_borg_and_is_itself_again_once_it_dies() {
    let mut g = game();
    let zombie = g.give(g.them, ZOMBIE.name, Zone::Battlefield);
    resolve(&mut g, ASSIMILATE.name, Some(zombie));
    assert_assimilated(&g, zombie, 3);
    assert!(!g.s.has_subtype(&g.t, zombie, Subtype::Zombie));
    resolve(&mut g, KILL.name, Some(zombie));
    assert_eq!(g.s.object(zombie).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(zombie).owner(), Some(g.them));
    assert!(g.s.has_subtype(&g.t, zombie, Subtype::Zombie));
    assert!(!g.s.types(&g.t, zombie).contains(Types::ARTIFACT));
}

#[test]
fn a_noncreature_artifact_becomes_a_zero_zero_creature_under_its_counter_and_stays_an_equipment() {
    let mut g = game();
    let sword = g.give(g.them, SWORD.name, Zone::Battlefield);
    resolve(&mut g, ASSIMILATE.name, Some(sword));
    assert_assimilated(&g, sword, 1);
    assert!(g.s.has_subtype(&g.t, sword, Subtype::Equipment));
}

#[test]
fn my_own_creature_is_assimilated_too() {
    let mut g = game();
    let zombie = g.give(g.me, ZOMBIE.name, Zone::Battlefield);
    resolve(&mut g, ASSIMILATE.name, Some(zombie));
    assert_assimilated(&g, zombie, 3);
}

#[test]
fn every_creature_the_words_named_at_first_is_assimilated() {
    let mut g = game();
    let theirs = [(); 2].map(|()| g.give(g.them, ZOMBIE.name, Zone::Battlefield));
    let mine = g.give(g.me, ZOMBIE.name, Zone::Battlefield);
    resolve(&mut g, ASSIMILATE_ALL.name, None);
    for zombie in theirs {
        assert_assimilated(&g, zombie, 3);
    }
    assert_eq!(g.s.counters_of(mine, CounterKind::PlusOne), 0);
    assert!(g.s.has_subtype(&g.t, mine, Subtype::Zombie));
}

#[test]
fn a_card_enters_as_a_borg_with_its_counter_and_an_instant_stays_where_it_is() {
    let mut g = game();
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    let zombie = g.give(g.them, ZOMBIE.name, Zone::Graveyard);
    let kill = g.give(g.them, KILL.name, Zone::Graveyard);
    let life = g.s.player(g.me).life();
    resolve(&mut g, ASSIMILATE_GRAVEYARDS.name, None);
    assert_assimilated(&g, zombie, 3);
    assert_eq!(g.s.object(kill).zone(), Zone::Graveyard);
    // What watches for an artifact Borg with a counter saw one enter (see CR 614.12).
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), life + 3);
}
