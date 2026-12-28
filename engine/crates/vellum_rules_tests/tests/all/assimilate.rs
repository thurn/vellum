//! Assimilate (CR 701.72): a permanent changes hands, gets a +1/+1 counter and becomes a Borg
//! artifact creature, and a card in another zone enters that way.

use vellum_card::prelude::*;
use vellum_card::{ObjectAbility, Subject};
use vellum_kernel::memos::{LinkKind, Memo};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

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

/// "{0}: Assimilate target permanent. {0}: Destroy each permanent assimilated with this artifact.
/// {0}: Target opponent gains control of target permanent. {0}: Sacrifice this artifact."
static COLLECTIVE: CardDef = card(
    "Test Collective",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[
            Ability::activated(Cost::NONE)
                .target(&ANY_PERMANENT)
                .effect(&assimilate(target())),
            Ability::activated(Cost::NONE).effect(&destroy(assimilated_with_this())),
            Ability::activated(Cost::NONE)
                .target(&ANY_PERMANENT)
                .effect(&modify(
                    target(),
                    &[Modification::ControlBy(&Players::EachOpponent)],
                    Duration::Indefinite,
                )),
            Ability::activated(Cost::NONE).effect(&sacrifice(this())),
        ],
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
/// The same cards with one that names what it assimilated.
static LINKED_CARDS: CardTable = CardTable::new(&[&LAND, &ASSIMILATE, &ZOMBIE, &COLLECTIVE]);
const LINKED_DECK: &Decklist = &[
    (24, "Test Land"),
    (2, "Test Assimilate"),
    (4, "Test Zombie"),
    (2, "Test Collective"),
];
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

/// Activates the ability of `slot` numbered `index`, choosing `target` if asked.
fn activate(g: &mut Game, slot: Slot, index: u8, target: Option<Slot>) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    });
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(target);
    }
}

fn assimilated_with(g: &Game, source: Slot, slot: Slot) -> bool {
    let link = LinkKind::AssimilatedWith;
    g.s.linked(link, g.s.object_ref(source)).contains(slot)
}

/// See CR 701.72c: "the second refers only to permanents that have been assimilated due to the
/// first."
#[test]
fn an_object_names_only_what_it_assimilated_itself() {
    let mut g = Game::with(&LINKED_CARDS, LINKED_DECK, Profile::EXACT);
    let [one, two] = [(); 2].map(|()| g.give(g.me, COLLECTIVE.name, Zone::Battlefield));
    let [ours, both, other] = [(); 3].map(|()| g.give(g.them, ZOMBIE.name, Zone::Battlefield));
    // The first assimilates one of them twice.
    for (source, target) in [(one, ours), (one, ours), (one, both), (two, both)] {
        activate(&mut g, source, 0, Some(target));
        g.pass_both();
    }
    resolve(&mut g, ASSIMILATE.name, Some(other));
    assert!(assimilated_with(&g, one, both) && assimilated_with(&g, two, both));
    activate(&mut g, two, 1, None);
    g.pass_both();
    let zone = |g: &Game, slot: Slot| g.s.object(slot).zone();
    assert_eq!(zone(&g, both), Zone::Graveyard);
    assert_eq!(zone(&g, ours), Zone::Battlefield);
    activate(&mut g, one, 1, None);
    g.pass_both();
    assert_eq!(zone(&g, ours), Zone::Graveyard);
    assert_eq!(zone(&g, other), Zone::Battlefield);
}

/// The ability on the stack finds the permanent though its source has left (see CR 113.7a) and
/// another player controls the permanent.
#[test]
fn the_link_outlives_its_source_and_a_change_of_control() {
    let mut g = Game::with(&LINKED_CARDS, LINKED_DECK, Profile::EXACT);
    let source = g.give(g.me, COLLECTIVE.name, Zone::Battlefield);
    let zombie = g.give(g.them, ZOMBIE.name, Zone::Battlefield);
    activate(&mut g, source, 0, Some(zombie));
    g.pass_both();
    activate(&mut g, source, 2, Some(zombie));
    g.pass_both();
    assert_eq!(g.s.controller(zombie), g.them);
    activate(&mut g, source, 1, None);
    activate(&mut g, source, 3, None);
    g.pass_both();
    assert_eq!(g.s.object(source).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.object(zombie).zone(), Zone::Graveyard);
}

/// A game in which no card says "assimilated with this" remembers nothing of it.
#[test]
fn nothing_is_remembered_where_no_card_asks() {
    let mut g = game();
    let zombie = g.give(g.them, ZOMBIE.name, Zone::Battlefield);
    resolve(&mut g, ASSIMILATE.name, Some(zombie));
    assert!(!(g.s.memos(zombie).iter()).any(|memo| matches!(memo, Memo::AssimilatedWith(_))));
}
