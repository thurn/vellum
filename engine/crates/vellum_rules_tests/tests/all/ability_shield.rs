//! "[This creature] can't be the target of abilities your opponents control."
//! ([`Governed::CantTargetWithAbilities`]): the ban as targets are chosen (CR 115.1c, CR 115.1d),
//! changed (CR 115.7a) and checked again as the ability resolves (CR 608.2b). It is about
//! abilities alone, and about those that an opponent of the creature's controller controls.

use vellum_card::effect::build::{destroy, modify, target};
use vellum_card::{
    Ability, CardDef, Cost, Duration, Effect, Face, Filter, Governed, Modification, ObjectAbility,
    Objects, Players, RuleChange, StackEffect, TargetChange, TargetKind, TargetSpec, Trigger,
    Types, When,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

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

const INSTANT: Face = Face {
    types: Types::INSTANT,
    has_mana_cost: true,
    ..Face::EMPTY
};

const ANY_CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

static SHIELD: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CantTargetWithAbilities(Objects::This),
    when: When::Never,
};

static SHIELDED: CardDef = card(
    "Test Ability Shield",
    &Face {
        abilities: &[Ability::rule_change(&SHIELD)],
        ..CREATURE
    },
);

static PLAIN: CardDef = card("Test Unshielded", &CREATURE);

/// An artifact: "{0}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Shield Tapper",
    &Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&ANY_CREATURE)
            .effect(&Effect::Tap(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "When this creature dies, destroy target creature."
static AVENGER: CardDef = card(
    "Test Shield Avenger",
    &Face {
        abilities: &[Ability::triggered(&Trigger::DIES)
            .target(&ANY_CREATURE)
            .effect(&destroy(target()))],
        ..CREATURE
    },
);

/// "Destroy target creature."
static KILL: CardDef = card(
    "Test Shield Kill",
    &Face {
        abilities: &[Ability::spell()
            .target(&ANY_CREATURE)
            .effect(&destroy(target()))],
        ..INSTANT
    },
);

/// "Gain control of target creature."
static SNATCH: CardDef = card(
    "Test Shield Snatch",
    &Face {
        abilities: &[Ability::spell().target(&ANY_CREATURE).effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))],
        ..INSTANT
    },
);

/// "Change the target of target spell or ability with a single target."
static REDIRECT: CardDef = card(
    "Test Shield Redirect",
    &Face {
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell_or_ability().with_a_single_target())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }))],
        ..INSTANT
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHIELDED, &PLAIN, &TAPPER, &AVENGER, &KILL, &SNATCH, &REDIRECT,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (10, LAND.name),
            (2, SHIELDED.name),
            (2, PLAIN.name),
            (1, TAPPER.name),
            (1, AVENGER.name),
            (2, KILL.name),
            (1, SNATCH.name),
            (1, REDIRECT.name),
        ],
        Profile::EXACT,
    )
}

fn creature(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    g.give(player, def.name, Zone::Battlefield)
}

const TAP: ObjectAbility = ObjectAbility::own(0);

/// Whether the open priority decision offers the tapper's ability.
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

/// The objects the stack entry at `place`, counted from the bottom, targets.
fn targets(g: &Game, place: usize) -> Vec<Option<Slot>> {
    let entry = &g.s.stack()[place];
    let slots = entry.targets.as_slice().iter();
    slots.map(|t| t.as_object().map(|r| r.slot)).collect()
}

#[test]
fn an_opponents_ability_cannot_target_it_and_their_spell_can() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, them, &SHIELDED);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    let kill = g.give(me, KILL.name, Zone::Hand);
    assert!(!offers_tap(&mut g, tapper), "it is the only creature");
    cast_at(&mut g, kill, shielded);
    g.pass_both();
    assert_eq!(g.s.object(shielded).zone(), Zone::Graveyard);
}

#[test]
fn its_controllers_ability_can_target_it() {
    let mut g = game();
    let me = g.me;
    let shielded = creature(&mut g, me, &SHIELDED);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    activate(&mut g, tapper);
    aim(&mut g, shielded);
    g.pass_both();
    assert!(g.s.object(shielded).is_tapped());
}

/// Each copy speaks of itself alone, and for its own controller's opponents.
#[test]
fn of_two_copies_only_the_opponents_is_out_of_reach() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = creature(&mut g, me, &SHIELDED);
    let theirs = creature(&mut g, them, &SHIELDED);
    let plain = creature(&mut g, them, &PLAIN);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    activate(&mut g, tapper);
    let d = g.current();
    assert!(object_index(&d, mine).is_some());
    assert!(object_index(&d, plain).is_some());
    assert!(object_index(&d, theirs).is_none());
}

/// The dies trigger is put on the stack once its source is in the graveyard.
#[test]
fn a_trigger_whose_source_has_left_cannot_target_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, them, &SHIELDED);
    let avenger = creature(&mut g, me, &AVENGER);
    let kill = g.give(me, KILL.name, Zone::Hand);
    cast_at(&mut g, kill, avenger);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    assert!(g.s.stack().is_empty(), "the trigger had no legal target");
    assert_eq!(g.s.object(avenger).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(shielded).zone(), Zone::Battlefield);
}

/// The ability was aimed at a creature of its own controller, which an opponent then took.
#[test]
fn an_ability_does_nothing_once_an_opponent_controls_its_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let shielded = creature(&mut g, me, &SHIELDED);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    let snatch = g.give(them, SNATCH.name, Zone::Hand);
    activate(&mut g, tapper);
    aim(&mut g, shielded);
    pass(&mut g);
    cast_at(&mut g, snatch, shielded);
    g.pass_both();
    assert_eq!(g.s.controller(shielded), them);
    g.pass_both();
    assert!(g.s.stack().is_empty());
    assert!(!g.s.object(shielded).is_tapped());
    // The new controller's opponent can't aim there again.
    assert!(!offers_tap(&mut g, tapper));
}

/// The creature's controller takes over the choice of target, but not the ability.
#[test]
fn an_opponents_ability_cannot_be_redirected_to_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &PLAIN);
    let shielded = creature(&mut g, them, &SHIELDED);
    let second = creature(&mut g, me, &PLAIN);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    let redirect = g.give(them, REDIRECT.name, Zone::Hand);
    activate(&mut g, tapper);
    aim(&mut g, first);
    pass(&mut g);
    g.pick(cast(redirect));
    g.pass_both();
    let d = g.current();
    if d.kind != DecisionKind::Priority {
        assert!(object_index(&d, shielded).is_none(), "{d:?}");
        aim(&mut g, second);
    }
    assert_eq!(targets(&g, 0), [Some(second)]);
}

#[test]
fn an_opponents_spell_can_be_redirected_to_it() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &PLAIN);
    let shielded = creature(&mut g, them, &SHIELDED);
    let kill = g.give(me, KILL.name, Zone::Hand);
    let redirect = g.give(them, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, kill, first);
    pass(&mut g);
    g.pick(cast(redirect));
    g.pass_both();
    assert_eq!(targets(&g, 0), [Some(shielded)]);
}
