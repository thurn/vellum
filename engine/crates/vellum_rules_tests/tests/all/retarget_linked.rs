//! Changing every target of an ability whose later targets must be the target player's
//! (CR 115.7a). The first target and those that follow it can only change together.

use vellum_card::effect::build::target;
use vellum_card::{
    Ability, CardDef, Cost, Effect, Face, Filter, ObjectAbility, Objects, SpecIx, StackEffect,
    TargetChange, TargetKind, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot};
use crate::facade::layout::Queue as _;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const fn card(name: &'static str, face: &'static Face) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
}

/// "{0}: Tap up to five target creatures target player controls."
static FROST: CardDef = card(
    "Test Linked Frost",
    &Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE)
            .targeting(&[
                TargetSpec::player(),
                TargetSpec::up_to(5, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .controlled_with_target(0),
            ])
            .effect(&Effect::Tap(Objects::Target(SpecIx::new(1))))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Change the targets of target spell or ability."
static CHANGE_TARGETS: CardDef = card(
    "Test Linked Change Targets",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell_or_ability())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeEveryTarget,
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Change the target of target spell or ability."
static CHANGE_TARGET: CardDef = card(
    "Test Linked Change Target",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::spell_or_ability())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(1),
    has_mana_cost: true,
    ..Face::EMPTY
};

// Distinct cards, since the engine offers one of several identical objects as one choice.
static ONE: CardDef = card("Test Linked One", &CREATURE);
static TWO: CardDef = card("Test Linked Two", &CREATURE);
static THREE: CardDef = card("Test Linked Three", &CREATURE);
static FOUR: CardDef = card("Test Linked Four", &CREATURE);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &FROST,
    &CHANGE_TARGETS,
    &CHANGE_TARGET,
    &ONE,
    &TWO,
    &THREE,
    &FOUR,
]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (10, LAND.name),
            (1, FROST.name),
            (1, CHANGE_TARGETS.name),
            (1, CHANGE_TARGET.name),
            (1, ONE.name),
            (1, TWO.name),
            (1, THREE.name),
            (1, FOUR.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    g
}

/// Answers each open decision until a player has priority: with `player` where they are offered,
/// with two where a number of targets is asked, with the first of `at` that is offered, or with
/// the first option.
fn aim(g: &mut Game, player: Seat, at: &[Slot]) {
    let mut left = at.to_vec();
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return;
        }
        let offered = |slot| object_index(&d, slot).or_else(|| index_of(&d, Opt::Object(slot)));
        let choice = index_of(&d, Opt::Player(player))
            .or_else(|| index_of(&d, Opt::Number(2)))
            .or_else(|| {
                let pick = left.iter().position(|&slot| offered(slot).is_some())?;
                offered(left.remove(pick))
            });
        g.choose(choice.unwrap_or(Choice(0)));
    }
}

/// `FROST`'s ability targets its controller and two of their creatures, and `change` then changes
/// its targets, with `theirs` of the other player's creatures to change to. Gives whether the
/// creatures of each player are tapped once the ability has resolved.
fn frost_changed_by(change: &CardDef, theirs: &[&CardDef]) -> (Vec<bool>, Vec<bool>) {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let mine = [&ONE, &TWO].map(|def| g.give(me, def.name, Zone::Battlefield));
    let theirs: Vec<Slot> = (theirs.iter())
        .map(|def| g.give(them, def.name, Zone::Battlefield))
        .collect();
    let frost = g.give(me, FROST.name, Zone::Battlefield);
    let change = g.give(me, change.name, Zone::Hand);
    g.current();
    g.pick(Opt::Activate {
        slot: frost,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, me, &mine);
    assert_eq!(g.s.stack()[0].targets.as_slice().len(), 3);
    g.pick(cast(change));
    aim(&mut g, them, &theirs);
    g.pass_both();
    aim(&mut g, them, &theirs);
    g.pass_both();
    let tapped = |of: &[Slot]| of.iter().map(|&at| g.s.object(at).is_tapped()).collect();
    (tapped(&mine), tapped(&theirs))
}

#[test]
fn every_target_moves_to_the_other_player_and_their_permanents() {
    for change in [&CHANGE_TARGETS, &CHANGE_TARGET] {
        let (mine, theirs) = frost_changed_by(change, &[&THREE, &FOUR]);
        assert_eq!(mine, [false, false], "{}", change.name);
        assert_eq!(theirs, [true, true], "{}", change.name);
    }
}

#[test]
fn no_target_moves_to_a_player_with_too_few_permanents() {
    for change in [&CHANGE_TARGETS, &CHANGE_TARGET] {
        let (mine, theirs) = frost_changed_by(change, &[&THREE]);
        assert_eq!(mine, [true, true], "{}", change.name);
        assert_eq!(theirs, [false], "{}", change.name);
    }
}
