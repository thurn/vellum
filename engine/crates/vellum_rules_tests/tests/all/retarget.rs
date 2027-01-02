//! Changing the targets of a spell or ability on the stack ([`StackEffect::ChangeTargets`],
//! CR 115.7), in each of its three forms: "change the target of" (every target must change),
//! "you may choose new targets for" (each target may be kept), and "change the target of ... to
//! [object]" (one target changes to a given object).

use vellum_card::effect::build::{deal_divided, destroy, gain_life, sequence, target};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Effect, Face, Filter, Keywords, ObjectAbility, Objects, Part,
    Players, Purpose, SpecIx, StackEffect, TargetChange, TargetKind, TargetSpec, Types,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::{Seat, Slot, SlotId as _};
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

const ANY_CREATURE: TargetSpec =
    TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE));

const fn instant(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// "Change the target of target spell with a single target."
static REDIRECT: CardDef = card(
    "Test Redirect",
    &instant(&[Ability::spell()
        .target(&TargetSpec::spell().with_a_single_target())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChangeTheTarget,
        }))]),
);

/// "You may choose new targets for target spell."
static SWERVE: CardDef = card(
    "Test Swerve",
    &instant(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&Effect::OnStack(StackEffect::ChangeTargets {
            of: target(),
            how: TargetChange::ChooseNew,
        }))]),
);

/// An artifact creature: "{0}: Change the target of target spell or ability to this creature."
static SKITE: CardDef = card(
    "Test Skite",
    &Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        power: Some(0),
        toughness: Some(4),
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::spell_or_ability())
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeOneTo(Objects::This),
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(1),
    toughness: Some(5),
    has_mana_cost: true,
    ..Face::EMPTY
};

// Distinct cards, since the engine offers one of several identical objects as one choice.
static ONE: CardDef = card("Test Retarget One", &CREATURE);
static TWO: CardDef = card("Test Retarget Two", &CREATURE);
static THREE: CardDef = card("Test Retarget Three", &CREATURE);

static SHROUDED: CardDef = card(
    "Test Retarget Hexproof",
    &Face {
        keywords: Keywords::HEXPROOF,
        ..CREATURE
    },
);

/// "Ward—Pay 3 life."
static WARDED: CardDef = card(
    "Test Retarget Ward",
    &Face {
        abilities: &[Ability::ward(Cost::part(&CostPart::Life(3)))],
        ..CREATURE
    },
);

/// "Destroy target creature."
static KILL: CardDef = card(
    "Test Retarget Kill",
    &instant(&[Ability::spell()
        .target(&ANY_CREATURE)
        .effect(&destroy(target()))]),
);

/// "Destroy two target creatures."
static DOUBLE_KILL: CardDef = card(
    "Test Retarget Double Kill",
    &instant(&[Ability::spell()
        .target(&TargetSpec {
            count: 2,
            ..ANY_CREATURE
        })
        .effect(&destroy(target()))]),
);

/// "Tap target creature. Untap target creature." Two separate targets that may be the same
/// creature.
static TAP_UNTAP: CardDef = card(
    "Test Retarget Tap Untap",
    &instant(&[Ability::spell()
        .targeting(&[ANY_CREATURE, ANY_CREATURE])
        .effect(&sequence(&[
            Effect::Tap(Objects::Target(SpecIx::new(0))),
            Effect::Untap(Objects::Target(SpecIx::new(1))),
        ]))]),
);

/// "Deal 4 damage divided as you choose among one, two, three or four target creatures."
static DIVIDE: CardDef = card(
    "Test Retarget Divide",
    &instant(&[Ability::spell()
        .target(&TargetSpec::creature().range(1, 4))
        .effect(&deal_divided(4))]),
);

/// "Counter target spell."
static NEGATE: CardDef = card(
    "Test Retarget Negate",
    &instant(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&vellum_card::effect::build::counter(target()))]),
);

/// "You gain 1 life."
static FILLER: CardDef = card(
    "Test Retarget Filler",
    &instant(&[Ability::spell().effect(&gain_life(Players::You, 1))]),
);

/// An artifact: "{0}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Retarget Tapper",
    &Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::NONE)
            .target(&ANY_CREATURE)
            .effect(&Effect::Tap(Objects::Target(SpecIx::new(0))))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static TARGETS_SINGLE_CREATURE: Filter = Filter::Targets {
    what: &vellum_card::Recipients::Permanents(Objects::All {
        zone: vellum_card::Zone::Battlefield,
        filter: Filter::Types(Types::CREATURE),
    }),
    only: true,
};

static TARGETS_ONLY_THIS: Filter = Filter::Targets {
    what: &vellum_card::Recipients::Permanents(Objects::This),
    only: true,
};

/// A creature: "{0}: Change the target of target spell that targets only a single creature to
/// this creature."
static DRUBB: CardDef = card(
    "Test Retarget Drubb",
    &Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::one(TargetKind::Spell, TARGETS_SINGLE_CREATURE))
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeAllTo(Objects::This),
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// A creature: "{0}: Change the target of target spell that targets only this creature."
static TORCHLING: CardDef = card(
    "Test Retarget Torchling",
    &Face {
        types: Types::CREATURE,
        power: Some(3),
        toughness: Some(3),
        abilities: &[Ability::activated(Cost::NONE)
            .target(&TargetSpec::one(TargetKind::Spell, TARGETS_ONLY_THIS))
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeTheTarget,
            }))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "{0}: Change the targets of target instant spell.", on a permanent that no other test card can
/// target.
static CHANGER: CardDef = card(
    "Test Retarget Changer",
    &Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::mana(vellum_card::mana("{0}")))
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::Types(Types::INSTANT),
            ))
            .effect(&Effect::OnStack(StackEffect::ChangeTargets {
                of: target(),
                how: TargetChange::ChangeEveryTarget,
            }))],
        ..Face::EMPTY
    },
);

static CARDS: CardTable = CardTable::new(&[
    &CHANGER,
    &LAND,
    &REDIRECT,
    &SWERVE,
    &SKITE,
    &ONE,
    &TWO,
    &THREE,
    &SHROUDED,
    &WARDED,
    &KILL,
    &DOUBLE_KILL,
    &TAP_UNTAP,
    &DIVIDE,
    &NEGATE,
    &FILLER,
    &TAPPER,
    &DRUBB,
    &TORCHLING,
]);

fn game() -> Game {
    let mut g = Game::with(
        &CARDS,
        &[
            (9, LAND.name),
            (1, CHANGER.name),
            (1, REDIRECT.name),
            (1, SWERVE.name),
            (1, SKITE.name),
            (1, ONE.name),
            (1, TWO.name),
            (1, THREE.name),
            (1, SHROUDED.name),
            (1, WARDED.name),
            (2, KILL.name),
            (1, DOUBLE_KILL.name),
            (1, TAP_UNTAP.name),
            (1, DIVIDE.name),
            (1, NEGATE.name),
            (1, FILLER.name),
            (1, TAPPER.name),
            (1, DRUBB.name),
            (1, TORCHLING.name),
        ],
        Profile::EXACT,
    );
    let me = g.me;
    g.main(me);
    g
}

/// Answers the open decision with the option that names each of `at` in turn, or with its
/// first option, until a player has priority.
fn aim(g: &mut Game, at: &[Slot]) {
    let mut left = at.to_vec();
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return;
        }
        let offered = |slot| object_index(&d, slot).or_else(|| index_of(&d, Opt::Object(slot)));
        let pick = left.iter().position(|&slot| offered(slot).is_some());
        let choice = pick.map_or(Choice(0), |i| offered(left.remove(i)).unwrap());
        g.choose(choice);
    }
}

fn cast_at(g: &mut Game, spell: Slot, at: &[Slot]) {
    g.pick(cast(spell));
    aim(g, at);
}

/// Puts a `def` onto the battlefield under `player`'s control, and brings the continuous
/// effects up to date so that the next spell cast sees it.
fn creature(g: &mut Game, player: Seat, def: &CardDef) -> Slot {
    let slot = g.give(player, def.name, Zone::Battlefield);
    g.current();
    slot
}

/// The player with priority passes it, without passing for the next player too.
fn pass(g: &mut Game) {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    g.choose(index_of(&d, Opt::Pass).unwrap());
}

/// Whether the open decision offers object `slot`.
fn offers(d: &crate::facade::Decision, slot: Slot) -> bool {
    object_index(d, slot).is_some() || index_of(d, Opt::Object(slot)).is_some()
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

/// The objects the stack entry at `place` (from the bottom) targets, in order.
fn targets(g: &Game, place: usize) -> Vec<Option<Slot>> {
    g.s.stack()[place]
        .targets
        .as_slice()
        .iter()
        .map(|t| t.as_object().map(|r| r.slot))
        .collect()
}

/// The open decision, which must be a forced change of a target: no option keeps it.
fn forced_change(g: &mut Game, kept: Slot) -> crate::facade::Decision {
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::ChangeTarget, "{d:?}");
    assert!(!offers(&d, kept), "the old target is not offered");
    d
}

#[test]
fn change_the_target_moves_a_kill_to_the_creature_its_controller_names() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &ONE);
    let second = creature(&mut g, them, &TWO);
    let third = creature(&mut g, them, &THREE);
    let kill = g.give(me, KILL.name, Zone::Hand);
    let redirect = g.give(them, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, kill, &[first]);
    pass(&mut g);
    cast_at(&mut g, redirect, &[kill]);
    g.pass_both();
    let d = forced_change(&mut g, first);
    assert_eq!(d.player, them, "the redirecting spell's controller chooses");
    assert!(offers(&d, second) && offers(&d, third));
    aim(&mut g, &[second]);
    assert_eq!(targets(&g, 0), [Some(second)]);
    g.pass_both();
    assert_eq!(zone(&g, second), Zone::Graveyard);
    assert_eq!(zone(&g, first), Zone::Battlefield);
}

#[test]
fn change_the_target_with_no_other_legal_target_leaves_it_unchanged() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let only = creature(&mut g, them, &ONE);
    let kill = g.give(me, KILL.name, Zone::Hand);
    let redirect = g.give(me, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, kill, &[only]);
    cast_at(&mut g, redirect, &[kill]);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority, "nothing is asked");
    assert_eq!(targets(&g, 0), [Some(only)]);
}

#[test]
fn a_spell_with_two_targets_has_no_single_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &ONE);
    let second = creature(&mut g, them, &TWO);
    let double = g.give(me, DOUBLE_KILL.name, Zone::Hand);
    let redirect = g.give(me, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, double, &[first, second]);
    assert!(!g.offers_cast(redirect), "two targets");

    // One creature chosen for two instances of the word "target" is two targets.
    let mut g = game();
    let first = creature(&mut g, them, &THREE);
    let both = g.give(me, TAP_UNTAP.name, Zone::Hand);
    let redirect = g.give(me, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, both, &[first, first]);
    assert_eq!(targets(&g, 0), [Some(first), Some(first)]);
    assert!(!g.offers_cast(redirect), "the same creature twice");
}

#[test]
fn a_counterspell_can_change_to_a_spell_above_it_or_the_redirector_never_itself() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let victim = creature(&mut g, them, &ONE);
    let kill = g.give(me, KILL.name, Zone::Hand);
    let negate = g.give(them, NEGATE.name, Zone::Hand);
    let filler = g.give(me, FILLER.name, Zone::Hand);
    let redirect = g.give(me, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, kill, &[victim]);
    pass(&mut g);
    cast_at(&mut g, negate, &[kill]);
    cast_at(&mut g, filler, &[]);
    cast_at(&mut g, redirect, &[negate]);
    g.pass_both();
    let d = forced_change(&mut g, kill);
    assert!(offers(&d, filler), "a spell above it");
    assert!(offers(&d, redirect), "the resolving spell");
    assert!(!offers(&d, negate), "never itself");
    aim(&mut g, &[redirect]);
    // The counterspell's new target has left the stack, so it does nothing.
    let negate_at = g.s.spell_stack_position(negate).unwrap();
    assert_eq!(targets(&g, negate_at), [Some(redirect)]);
    g.pass_both(); // the filler
    g.pass_both(); // the counterspell, whose target is gone
    assert_eq!(zone(&g, negate), Zone::Graveyard);
    g.pass_both();
    assert_eq!(zone(&g, victim), Zone::Graveyard, "the kill resolved");
}

#[test]
fn choose_new_targets_can_keep_an_illegal_target_and_change_another() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &ONE);
    let second = creature(&mut g, them, &TWO);
    let third = creature(&mut g, them, &THREE);
    let both = g.give(me, TAP_UNTAP.name, Zone::Hand);
    let swerve = g.give(me, SWERVE.name, Zone::Hand);
    let kill = g.give(me, KILL.name, Zone::Hand);
    cast_at(&mut g, both, &[first, second]);
    cast_at(&mut g, swerve, &[both]);
    cast_at(&mut g, kill, &[first]);
    g.pass_both();
    assert_eq!(zone(&g, first), Zone::Graveyard);
    g.pass_both();
    // The first target, now illegal after leaving the battlefield, is offered to be kept as
    // the first option (`Opt::Done` so a non-current object ref cannot collide with its slot).
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert_eq!(d.prompt.part, Part::Pick);
    assert_eq!(index_of(&d, Opt::Done), Some(Choice(0)));
    g.choose(Choice(0));
    let d = g.current();
    assert_eq!(index_of(&d, Opt::Object(second)), Some(Choice(0)));
    aim(&mut g, &[third]);
    assert_eq!(targets(&g, 0), [Some(first), Some(third)]);
}

#[test]
fn a_new_target_may_not_repeat_another_target_of_the_same_word() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &ONE);
    let second = creature(&mut g, them, &TWO);
    let third = creature(&mut g, them, &THREE);
    let double = g.give(me, DOUBLE_KILL.name, Zone::Hand);
    let swerve = g.give(me, SWERVE.name, Zone::Hand);
    cast_at(&mut g, double, &[first, second]);
    cast_at(&mut g, swerve, &[double]);
    g.pass_both();
    // Under CR 115.7e only the final targets must be distinct, so the first choice may take
    // `second` while the second target is still undecided, as long as the second can move.
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert!(offers(&d, second));
    assert!(offers(&d, third));
    // Once the first target takes `second`, the second choice may not repeat it.
    let pick_second = object_index(&d, second)
        .or_else(|| index_of(&d, Opt::Object(second)))
        .unwrap();
    g.choose(pick_second);
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    assert!(!offers(&d, second), "already chosen for the same word");
    assert!(offers(&d, first));
    assert!(offers(&d, third));
}

#[test]
fn a_divided_amount_stays_with_its_target_when_the_target_changes() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &ONE);
    let second = creature(&mut g, them, &TWO);
    let third = creature(&mut g, them, &THREE);
    let divide = g.give(me, DIVIDE.name, Zone::Hand);
    let swerve = g.give(me, SWERVE.name, Zone::Hand);
    g.pick(cast(divide));
    g.pick(Opt::Number(2));
    // Divides with the first offered split.
    aim(&mut g, &[first, second]);
    let at = [first, second];
    assert_eq!(targets(&g, 0), at.map(Some));
    cast_at(&mut g, swerve, &[divide]);
    g.pass_both();
    g.choose(Choice(0)); // keeps the first target
    aim(&mut g, &[third]);
    g.pass_both();
    let damage = [first, second, third].map(|slot| g.s.object(slot).damage());
    // The second creature's share went to the third, and the first kept its own.
    assert_eq!(damage[1], 0, "{damage:?}");
    assert_eq!(damage[0] + damage[2], 4, "{damage:?}");
    assert!(damage[0] > 0 && damage[2] > 0, "{damage:?}");
}

#[test]
fn a_spell_redirected_to_a_ward_creature_triggers_ward_its_controller_pays() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plain = creature(&mut g, them, &ONE);
    let warded = creature(&mut g, them, &WARDED);
    let kill = g.give(me, KILL.name, Zone::Hand);
    let redirect = g.give(them, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, kill, &[plain]);
    pass(&mut g);
    cast_at(&mut g, redirect, &[kill]);
    g.pass_both();
    aim(&mut g, &[warded]);
    assert_eq!(g.s.stack().len(), 2, "the kill and the ward trigger");
    g.pass_both();
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::UnlessPaysLife);
    assert_eq!(d.player, me, "the kill's controller pays");
    g.pick(Opt::No);
    assert_eq!(zone(&g, kill), Zone::Graveyard, "countered");
    assert_eq!(zone(&g, warded), Zone::Battlefield);
}

#[test]
fn hexproof_is_read_from_the_changed_spells_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plain = creature(&mut g, them, &ONE);
    let theirs = creature(&mut g, them, &SHROUDED);
    let mine = creature(&mut g, me, &SHROUDED);
    let other = creature(&mut g, them, &TWO);
    let kill = g.give(me, KILL.name, Zone::Hand);
    let redirect = g.give(them, REDIRECT.name, Zone::Hand);
    cast_at(&mut g, kill, &[plain]);
    pass(&mut g);
    cast_at(&mut g, redirect, &[kill]);
    g.pass_both();
    let d = forced_change(&mut g, plain);
    assert!(
        !offers(&d, theirs),
        "hexproof against the kill's controller"
    );
    assert!(offers(&d, mine));
    assert!(offers(&d, other));
}

#[test]
fn change_one_to_moves_the_target_to_the_named_object() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plain = creature(&mut g, them, &ONE);
    let skite = creature(&mut g, them, &SKITE);
    let kill = g.give(me, KILL.name, Zone::Hand);
    cast_at(&mut g, kill, &[plain]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: skite,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[kill]);
    g.pass_both();
    assert_eq!(targets(&g, 0), [Some(skite)]);
}

#[test]
fn change_one_to_does_nothing_when_the_object_is_not_a_legal_target() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let skite = creature(&mut g, them, &SKITE);
    let filler = g.give(me, FILLER.name, Zone::Hand);
    let negate = g.give(me, NEGATE.name, Zone::Hand);
    cast_at(&mut g, filler, &[]);
    cast_at(&mut g, negate, &[filler]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: skite,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[negate]);
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(targets(&g, 1), [Some(filler)], "a creature is not a spell");
}

#[test]
fn change_one_to_asks_which_target_when_several_could_change() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = creature(&mut g, them, &ONE);
    let second = creature(&mut g, them, &TWO);
    let skite = creature(&mut g, them, &SKITE);
    let double = g.give(me, DOUBLE_KILL.name, Zone::Hand);
    cast_at(&mut g, double, &[first, second]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: skite,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[double]);
    g.pass_both();
    let d = g.current();
    assert_eq!(d.prompt.purpose, Purpose::ChangeTarget);
    assert_eq!(d.player, them);
    assert!(offers(&d, first) && offers(&d, second));
    aim(&mut g, &[second]);
    assert_eq!(targets(&g, 0), [Some(first), Some(skite)]);
}

#[test]
fn an_ability_can_be_retargeted() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plain = creature(&mut g, them, &ONE);
    let skite = creature(&mut g, them, &SKITE);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    g.pick(Opt::Activate {
        slot: tapper,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[plain]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: skite,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[]);
    g.pass_both();
    assert_eq!(targets(&g, 0), [Some(skite)]);
    g.pass_both();
    assert!(g.s.object(skite).is_tapped());
    assert!(!g.s.object(plain).is_tapped());
}

#[test]
fn change_all_to_moves_a_single_target_to_the_named_object() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plain = creature(&mut g, them, &ONE);
    let drubb = creature(&mut g, them, &DRUBB);
    let kill = g.give(me, KILL.name, Zone::Hand);
    cast_at(&mut g, kill, &[plain]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: drubb,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[kill]);
    g.pass_both();
    assert_eq!(targets(&g, 0), [Some(drubb)]);
}

#[test]
fn change_all_to_moves_both_targets_when_they_name_the_same_creature() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let plain = creature(&mut g, them, &ONE);
    let drubb = creature(&mut g, them, &DRUBB);
    let tap_untap = g.give(me, TAP_UNTAP.name, Zone::Hand);
    cast_at(&mut g, tap_untap, &[plain, plain]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: drubb,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[tap_untap]);
    g.pass_both();
    assert_eq!(targets(&g, 0), [Some(drubb), Some(drubb)]);
}

#[test]
fn change_the_target_moves_repeated_targets_of_the_same_creature_together() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let torch = creature(&mut g, them, &TORCHLING);
    let other = creature(&mut g, them, &ONE);
    let _third = creature(&mut g, them, &TWO);
    let tap_untap = g.give(me, TAP_UNTAP.name, Zone::Hand);
    cast_at(&mut g, tap_untap, &[torch, torch]);
    pass(&mut g);
    g.pick(Opt::Activate {
        slot: torch,
        ability: ObjectAbility::own(0),
    });
    aim(&mut g, &[tap_untap]);
    g.pass_both();
    let d = forced_change(&mut g, torch);
    assert!(offers(&d, other));
    aim(&mut g, &[other]);
    assert_eq!(targets(&g, 0), [Some(other), Some(other)]);
}

/// Two identical tokens are one stack in the large layout, and both can become targets: choosing one
/// leaves the other for the later target.
#[test]
fn two_targets_can_move_onto_two_tokens_of_one_stack() {
    use crate::facade::{Large, Replay, Scratch, Step, apply, next};
    for (tokens, changes) in [(1, false), (2, true), (3, true)] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let changer = creature(&mut g, them, &CHANGER);
        let old = [creature(&mut g, them, &ONE), creature(&mut g, them, &TWO)];
        let kill = g.give(me, DOUBLE_KILL.name, Zone::Hand);
        cast_at(&mut g, kill, &old);
        pass(&mut g);
        // Neither old target can be chosen again, so only the tokens are left.
        for slot in old {
            g.s.move_object(
                &mut crate::facade::replacement::event::Sink::off(),
                slot,
                Zone::Graveyard,
                crate::facade::zone::Place::Top,
            )
            .unwrap();
        }
        let mut large = g.s.widen();
        super::mana_stacks::token_stack(&g.t, &mut large, them, &THREE, tokens);
        let mut x = Scratch::<Large>::new();
        let mut asked = 0;
        let mut activated = false;
        loop {
            let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
                panic!("the game goes on");
            };
            if d.kind == DecisionKind::Priority && activated && large.stack().len() == 1 {
                break;
            }
            asked += usize::from(d.prompt.purpose == Purpose::ChangeTarget);
            let ability = (0..d.len() as u16).map(Choice).find(|&c| {
                !activated
                    && matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. })
                        if slot == changer.to().unwrap())
            });
            activated |= ability.is_some();
            apply(
                &mut large,
                &g.t,
                &mut x,
                &mut Replay,
                ability.unwrap_or(Choice(0)),
            );
        }
        let entry = &large.stack()[0];
        let slots: Vec<_> = (entry.targets.iter())
            .map(|target| target.as_object().unwrap().slot)
            .collect();
        assert_ne!(slots[0], slots[1]);
        let moved = (slots.iter()).all(|&slot| {
            large.object(slot).zone() == Zone::Battlefield && large.multiplicity(slot) == 1
        });
        assert_eq!(moved, changes, "{tokens} tokens, asked {asked} times");
    }
}
