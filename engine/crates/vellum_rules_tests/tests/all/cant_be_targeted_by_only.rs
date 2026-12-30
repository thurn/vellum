//! "Can't be the target of spells that can target only Walls or of abilities that can target only
//! Walls" ([`Governed::CantBeTargetedByOnly`]), with test-only cards (see CR 601.2c and
//! CR 115.1). The question is about the printed target words.

use vellum_card::prelude::*;
use vellum_card::{Modal, Mode, ModeCount};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const WALLS: Filter = Filter::Subtype(Subtype::Wall);
const WALL_WORD: &[TargetSpec] = &[TargetSpec::permanent(WALLS)];
const CREATURE_WORD: &[TargetSpec] = &[TargetSpec::creature()];

const WALL_FACE: Face = FREE
    .types(Types::CREATURE)
    .subtypes(Subtypes::of(&[Subtype::Wall]))
    .power_toughness(0, 9);

static SHADOW: CardDef = card(
    "Test Shadow Wall",
    &[WALL_FACE.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::CantBeTargetedByOnly(Objects::This, &WALLS),
        when: When::Never,
    })])],
);
static STONE: CardDef = card("Test Stone Wall", &[WALL_FACE]);
static WOOD: CardDef = card("Test Wood Wall", &[WALL_FACE]);
static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static BREACH: CardDef = card(
    "Test Breach",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(WALLS))
        .effect(&destroy(target()))])],
);
static BOLT: CardDef = card(
    "Test Bolt",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);
static SAPPER: CardDef = card(
    "Test Sapper",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            WALLS,
            Filter::Blocking,
        ])))
        .effect(&destroy(target()))])],
);
static EITHER: CardDef = card(
    "Test Either Way",
    &[FREE
        .types(Types::INSTANT)
        .abilities(&[Ability::modal(&Modal {
            tiered: false,
            choose: ModeCount::ONE,
            repeat: false,
            modes: &[
                Mode::new(&destroy(target()), WALL_WORD),
                Mode::new(&destroy(target()), CREATURE_WORD),
            ],
            extra: None,
            shared: None,
            spree: false,
            escalate: ManaCost::NONE,
        })])],
);
/// An artifact with "{0}: Destroy target Wall."
static RAM: CardDef = card(
    "Test Ram",
    &[FREE
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE)
            .target(&TargetSpec::permanent(WALLS))
            .effect(&destroy(target()))])],
);
static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHADOW, &STONE, &WOOD, &BEAR, &BREACH, &BOLT, &SAPPER, &EITHER, &RAM,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, SHADOW.name),
    (1, STONE.name),
    (1, WOOD.name),
    (1, BEAR.name),
    (1, BREACH.name),
    (1, BOLT.name),
    (1, SAPPER.name),
    (1, EITHER.name),
    (1, RAM.name),
];

/// The opponent's Shadow Wall beside two plain Walls, so that a target is always a choice.
fn board() -> (Game, [Slot; 3]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let them = g.them;
    let walls = [SHADOW.name, STONE.name, WOOD.name].map(|n| g.give(them, n, Zone::Battlefield));
    (g, walls)
}

/// Whether the open target decision offers each of `walls`.
fn offered(g: &mut Game, walls: [Slot; 3]) -> [bool; 3] {
    let d = g.decide();
    walls.map(|wall| object_index(&d, wall).is_some())
}

fn cast_new(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
}

#[test]
fn a_spell_that_can_target_only_walls_cant_target_it() {
    let (mut g, walls) = board();
    cast_new(&mut g, BREACH.name);
    assert_eq!(offered(&mut g, walls), [false, true, true]);
}

#[test]
fn a_spell_that_can_target_any_creature_can() {
    let (mut g, walls) = board();
    cast_new(&mut g, BOLT.name);
    assert_eq!(offered(&mut g, walls), [true; 3]);
}

/// The 2004-10-04 ruling: a modal spell with a mode that can target other things can target it,
/// in either mode.
#[test]
fn a_modal_spell_with_a_creature_mode_can_in_both_modes() {
    for mode in [0, 1] {
        let (mut g, walls) = board();
        cast_new(&mut g, EITHER.name);
        g.pick(Opt::Number(mode));
        assert_eq!(offered(&mut g, walls), [true; 3], "{mode}");
    }
}

#[test]
fn an_ability_that_can_target_only_walls_cant_target_it() {
    let (mut g, walls) = board();
    let ram = g.give(g.me, RAM.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: ram,
        ability: ObjectAbility::own(0),
    });
    assert_eq!(offered(&mut g, walls), [false, true, true]);
}

#[test]
fn its_controllers_own_spell_is_stopped_too() {
    let (mut g, walls) = board();
    g.main(g.them);
    let spell = g.give(g.them, BREACH.name, Zone::Hand);
    g.pick(cast(spell));
    assert_eq!(offered(&mut g, walls), [false, true, true]);
}

#[test]
fn blocking_wall_is_a_wall_alone() {
    let (mut g, walls) = board();
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    g.at(g.me, TurnStep::EndOfCombat);
    let attacker = g.s.permanent_at(bear).unwrap();
    g.s.declare_attacker(attacker, g.them);
    for wall in walls {
        let blocker = g.s.permanent_at(wall).unwrap();
        g.s.declare_blocker(blocker);
        g.s.block(blocker, attacker).unwrap();
    }
    cast_new(&mut g, SAPPER.name);
    assert_eq!(g.current().kind, DecisionKind::Target);
    assert_eq!(offered(&mut g, walls), [false, true, true]);
}
