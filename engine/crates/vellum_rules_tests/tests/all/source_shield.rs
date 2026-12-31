//! "[This creature] can't be the target of abilities from artifact sources your opponents control."
//! ([`Governed::CantBeTargetedByOpponentsAbilities`]): the ban as targets are chosen (CR 115.1c)
//! and checked again as the ability resolves (CR 608.2b), when its source may have left. It stops
//! neither the abilities of other sources nor artifact spells.

use vellum_card::effect::build::{destroy, modify, target};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Duration, Effect, Face, Filter, Governed, Modification,
    ObjectAbility, Objects, Players, RuleChange, TargetKind, TargetSpec, Types, When,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

mod enchanted;

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    vellum_card::prelude::card(name, std::slice::from_ref(face))
}

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(5),
    has_mana_cost: true,
    ..Face::EMPTY
};

const ANY_CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

static SHIELD: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedByOpponentsAbilities {
        objects: Objects::This,
        sources: Filter::Types(Types::ARTIFACT),
    },
    when: When::Never,
};

static SHIELDED: CardDef = card(
    "Test Source Shield",
    &Face {
        abilities: &[Ability::rule_change(&SHIELD)],
        ..CREATURE
    },
);

const TAPS: &[Ability] = &[Ability::activated(Cost::NONE)
    .target(&ANY_CREATURE)
    .effect(&Effect::Tap(target()))];

/// An artifact: "{0}: Tap target creature."
static ENGINE: CardDef = card(
    "Test Source Engine",
    &Face {
        types: Types::ARTIFACT,
        abilities: TAPS,
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// An enchantment with the same ability.
static CHARM: CardDef = card(
    "Test Source Charm",
    &Face {
        types: Types::ENCHANTMENT,
        abilities: TAPS,
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// An artifact: "Sacrifice this artifact: Tap target creature."
static BOMB: CardDef = card(
    "Test Source Bomb",
    &Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .target(&ANY_CREATURE)
            .effect(&Effect::Tap(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// An artifact instant, which no printed card is: "Destroy target creature."
static KILL: CardDef = card(
    "Test Source Kill",
    &Face {
        types: Types::INSTANT.union(Types::ARTIFACT),
        abilities: &[Ability::spell()
            .target(&ANY_CREATURE)
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Gain control of target creature."
static SNATCH: CardDef = card(
    "Test Source Snatch",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().target(&ANY_CREATURE).effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Gain control of target artifact."
static SEIZE: CardDef = card(
    "Test Source Seize",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHIELDED, &ENGINE, &CHARM, &BOMB, &KILL, &SNATCH, &SEIZE,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (14, LAND.name),
            (2, SHIELDED.name),
            (1, ENGINE.name),
            (1, CHARM.name),
            (1, BOMB.name),
            (1, KILL.name),
            (1, SNATCH.name),
            (1, SEIZE.name),
        ],
        Profile::EXACT,
    )
}

fn creature(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    g.give(player, def.name, Zone::Battlefield)
}

const TAP: ObjectAbility = ObjectAbility::own(0);

/// Whether the open priority decision offers the ability of `tapper`.
fn offers_tap(g: &mut Game, tapper: Slot) -> bool {
    let d = g.current();
    index_of(
        &d,
        Opt::Activate {
            slot: tapper,
            ability: TAP,
        },
    )
    .is_some()
}

fn activate(g: &mut Game, tapper: Slot) {
    g.pick(Opt::Activate {
        slot: tapper,
        ability: TAP,
    });
}

/// Answers a choice of target with `slot`. A sole legal target is chosen without a question.
fn aim(g: &mut Game, slot: Slot) {
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        let at = object_index(&d, slot).unwrap_or_else(|| panic!("{slot} not offered in {d:?}"));
        g.choose(at);
    }
}

fn cast_at(g: &mut Game, spell: Slot, at: Slot) {
    g.pick(cast(spell));
    aim(g, at);
}

fn pass(g: &mut Game) {
    let d = g.current();
    g.choose(index_of(&d, Opt::Pass).expect("priority"));
}

#[test]
fn only_an_opponents_artifact_cannot_aim_an_ability_at_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, them, &SHIELDED);
    let engine = g.give(me, ENGINE.name, Zone::Battlefield);
    let charm = g.give(me, CHARM.name, Zone::Battlefield);
    assert!(!offers_tap(&mut g, engine), "it is the only creature");
    activate(&mut g, charm);
    g.pass_both();
    assert!(g.s.object(shielded).is_tapped());
}

/// Each copy speaks of itself alone, and for its own controller's opponents.
#[test]
fn its_controllers_artifact_can_aim_at_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = creature(&mut g, me, &SHIELDED);
    let theirs = creature(&mut g, them, &SHIELDED);
    let engine = g.give(me, ENGINE.name, Zone::Battlefield);
    activate(&mut g, engine);
    aim(&mut g, mine);
    g.pass_both();
    assert!(g.s.object(mine).is_tapped());
    assert!(!g.s.object(theirs).is_tapped());
}

#[test]
fn an_opponents_artifact_spell_can_target_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, them, &SHIELDED);
    let kill = g.give(me, KILL.name, Zone::Hand);
    cast_at(&mut g, kill, shielded);
    g.pass_both();
    assert_eq!(g.s.object(shielded).zone(), Zone::Graveyard);
}

/// The artifact was sacrificed as a cost, and was an artifact when it left.
#[test]
fn an_artifact_that_has_left_is_still_an_artifact_source() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, me, &SHIELDED);
    let bomb = g.give(me, BOMB.name, Zone::Battlefield);
    let snatch = g.give(them, SNATCH.name, Zone::Hand);
    activate(&mut g, bomb);
    aim(&mut g, shielded);
    assert_eq!(g.s.object(bomb).zone(), Zone::Graveyard);
    pass(&mut g);
    cast_at(&mut g, snatch, shielded);
    g.pass_both();
    assert_eq!(g.s.controller(shielded), them);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert!(!g.s.object(shielded).is_tapped());
}

/// The ability is still its first controller's, but its source is now an opponent's.
#[test]
fn it_asks_who_controls_the_source_as_the_ability_resolves() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, me, &SHIELDED);
    let engine = g.give(me, ENGINE.name, Zone::Battlefield);
    let seize = g.give(them, SEIZE.name, Zone::Hand);
    activate(&mut g, engine);
    aim(&mut g, shielded);
    pass(&mut g);
    cast_at(&mut g, seize, engine);
    g.pass_both();
    assert_eq!(g.s.controller(engine), them);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert!(!g.s.object(shielded).is_tapped());
}
