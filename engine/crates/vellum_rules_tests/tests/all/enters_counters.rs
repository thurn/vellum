//! Keywords that decide as a permanent enters how many +1/+1 or charge counters it gets:
//! sunburst, which counts the colors of mana spent to cast it, and bloodthirst, which asks
//! whether an opponent was dealt damage this turn.

use vellum_card::effect::build::{counter, create_copy, deal_damage_to_any_target, target, you};
use vellum_card::{
    Amount, Effect, Filter, KeywordEffect, LayerSpec, ManaColor, ManaCost, ManaSet, Modification,
    Objects, Players, Replacement, Subtype, SubtypeWords, Subtypes, TargetSpec, Trigger,
};

use super::LAND;
use super::cast::{Game, ISLAND, cast};
use super::countdowns::{next_turn, settle};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

/// "{T}: Add {R}."
pub(super) static MOUNTAIN: CardDef = vellum_card::definition::card(
    "Test Red Land",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))],
        ..Face::EMPTY
    }],
);

/// "{T}: Add {C}."
pub(super) static WASTES: CardDef = vellum_card::definition::card(
    "Test Colorless Land",
    &[Face {
        types: Types::LAND,
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless))],
        ..Face::EMPTY
    }],
);

/// {3}: an artifact with sunburst.
static PRISM: CardDef = vellum_card::definition::card(
    "Test Prism",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        cost: ManaCost::generic(3),
        abilities: &[Ability::sunburst()],
        ..Face::EMPTY
    }],
);

/// {3}: a 1/1 artifact creature with sunburst.
pub(super) static ORACLE: CardDef = vellum_card::definition::card(
    "Test Sunburst Creature",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        has_mana_cost: true,
        cost: ManaCost::generic(3),
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::sunburst()],
        ..Face::EMPTY
    }],
);

/// "Each artifact is a 1/1 artifact creature."
pub(super) static ANIMATOR: CardDef = vellum_card::definition::card(
    "Test Animator",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::ARTIFACT),
            },
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        })],
        ..Face::EMPTY
    }],
);

/// {0}: "Create a token that's a copy of target artifact."
static COPIER: CardDef = vellum_card::definition::card(
    "Test Copier",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&const { TargetSpec::permanent(Filter::Types(Types::ARTIFACT)) })
            .effect(&const { create_copy(you(), target()) })],
        ..Face::EMPTY
    }],
);

/// {1}: a 1/1 with "Bloodthirst 2".
static BERSERKER: CardDef = vellum_card::definition::card(
    "Test Berserker",
    &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        cost: ManaCost::generic(1),
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::bloodthirst(2)],
        ..Face::EMPTY
    }],
);

/// {0}: "This spell deals 1 damage to any target."
static PING: CardDef = vellum_card::definition::card(
    "Test Ping",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&const { TargetSpec::any_target() })
            .effect(&const { deal_damage_to_any_target(1) })],
        ..Face::EMPTY
    }],
);

/// A planeswalker with loyalty 3 and no abilities.
static WALKER: CardDef = vellum_card::definition::card(
    "Test Walker",
    &[Face::EMPTY.types(Types::PLANESWALKER).loyalty(3)],
);

/// "Prevent all damage that would be dealt to you."
static SHELTER: CardDef = vellum_card::definition::card(
    "Test Shelter",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(
            &const { Replacement::prevents_damage_to(Players::You) },
        )])],
);

const VAMPIRE_CREATURE: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Subtype(Subtype::Vampire),
]);
const GRANT_BLOODTHIRST_3: KeywordEffect =
    vellum_card::effect::grant_spell_ability(Objects::TriggeredOn, 0);

/// "Whenever you cast a Vampire creature spell, it gains bloodthirst 3."
static BLOODLORD: CardDef = vellum_card::definition::card(
    "Test Bloodlord",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Vampire])),
        has_mana_cost: true,
        power: Some(3),
        toughness: Some(3),
        abilities: &[
            Ability::triggered(&const { Trigger::casts(Players::You, VAMPIRE_CREATURE) })
                .effect(&Effect::Keyword(&GRANT_BLOODTHIRST_3)),
        ],
        grants: &[Ability::bloodthirst(3)],
        ..Face::EMPTY
    }],
);

/// {1}: a 1/1 Vampire creature with no abilities.
static VAMPIRE: CardDef = vellum_card::definition::card(
    "Test Vampire",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Vampire])),
        has_mana_cost: true,
        cost: ManaCost::generic(1),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// {1}: a 1/1 Vampire creature with "Bloodthirst 1".
static THIRSTY_VAMPIRE: CardDef = vellum_card::definition::card(
    "Test Thirsty Vampire",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Vampire])),
        has_mana_cost: true,
        cost: ManaCost::generic(1),
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::bloodthirst(1)],
        ..Face::EMPTY
    }],
);

/// {1}: a 1/1 Goblin creature (not a Vampire).
static NON_VAMPIRE: CardDef = vellum_card::definition::card(
    "Test Non-Vampire",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Goblin])),
        has_mana_cost: true,
        cost: ManaCost::generic(1),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// {0}: "Counter target spell."
pub(super) static COUNTERSPELL: CardDef = vellum_card::definition::card(
    "Test Counterspell",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&const { TargetSpec::spell() })
            .effect(&const { counter(target()) })],
        ..Face::EMPTY
    }],
);

/// {0}: "Copy target spell."
pub(super) static FORK: CardDef = vellum_card::definition::card(
    "Test Fork",
    &[Face {
        has_mana_cost: true,
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&const { TargetSpec::spell() })
            .effect(&Effect::CopySpell {
                spells: target(),
                count: Amount::Fixed(1),
                except: None,
                new_targets: false,
                controller: Players::You,
            })],
        ..Face::EMPTY
    }],
);

/// A 1/1 with "As this creature enters, remove all counters from all permanents. This creature enters
/// with a +1/+1 counter on it for each counter removed this way."
static THIEF: CardDef = vellum_card::definition::card(
    "Test Thief",
    &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::replacing(
            &Replacement::remove_every_counter_as_enters(1, &Filter::Any),
        )],
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &THIEF,
    &LAND,
    &ISLAND,
    &MOUNTAIN,
    &WASTES,
    &PRISM,
    &ORACLE,
    &ANIMATOR,
    &COPIER,
    &BERSERKER,
    &PING,
    &WALKER,
    &SHELTER,
    &BLOODLORD,
    &VAMPIRE,
    &THIRSTY_VAMPIRE,
    &NON_VAMPIRE,
    &COUNTERSPELL,
    &FORK,
]);

const DECK: &Decklist = &[
    (4, "Test Thief"),
    (8, LAND.name),
    (8, ISLAND.name),
    (8, MOUNTAIN.name),
    (8, WASTES.name),
    (2, PRISM.name),
    (2, ORACLE.name),
    (1, ANIMATOR.name),
    (2, COPIER.name),
    (2, BERSERKER.name),
    (4, PING.name),
    (1, WALKER.name),
    (1, SHELTER.name),
    (2, BLOODLORD.name),
    (2, VAMPIRE.name),
    (1, THIRSTY_VAMPIRE.name),
    (1, NON_VAMPIRE.name),
    (1, COUNTERSPELL.name),
    (1, FORK.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the starting player's `card` with `lands` and resolves it, taking the first payment
/// plan if asked.
pub(super) fn cast_with(g: &mut Game, lands: &[&CardDef], card: &CardDef) -> Slot {
    for land in lands {
        g.give(g.me, land.name, Zone::Battlefield);
    }
    let slot = g.give(g.me, card.name, Zone::Hand);
    g.pick(cast(slot));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    settle(g);
    slot
}

/// The starting player casts a Test Ping at `at`.
fn ping(g: &mut Game, at: Opt) {
    let ping = g.give(g.me, PING.name, Zone::Hand);
    g.pick(cast(ping));
    g.pick(at);
    settle(g);
}

pub(super) const THREE_COLORS: [&CardDef; 3] = [&LAND, &ISLAND, &MOUNTAIN];

#[test]
fn sunburst_cast_with_three_colors_enters_with_three_charge_counters() {
    let mut g = game();
    let prism = cast_with(&mut g, &THREE_COLORS, &PRISM);
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 3);
    assert_eq!(g.s.counters_of(prism, CounterKind::PlusOne), 0);
}

#[test]
fn sunburst_cast_with_colorless_mana_enters_with_no_counters() {
    let mut g = game();
    let prism = cast_with(&mut g, &[&WASTES, &WASTES, &WASTES], &PRISM);
    assert_eq!(g.s.object(prism).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 0);
}

/// CR 702.44b: "Sunburst adds counters only if the object with sunburst is entering the
/// battlefield from the stack as a resolving spell".
#[test]
fn sunburst_put_onto_the_battlefield_by_an_effect_gets_no_counters() {
    let mut g = game();
    let prism = g.give(g.me, PRISM.name, Zone::Hand);
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        prism,
        Zone::Battlefield,
        Reason::Effect,
    )
    .unwrap();
    assert_eq!(g.s.object(prism).zone(), Zone::Battlefield);
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 0);
}

#[test]
fn a_token_copy_of_a_sunburst_permanent_gets_no_counters() {
    let mut g = game();
    let prism = cast_with(&mut g, &THREE_COLORS, &PRISM);
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    g.pick(cast(copier));
    if g.current().kind == DecisionKind::Target {
        g.pick_object(prism);
    }
    settle(&mut g);
    let token =
        g.s.battlefield()
            .iter()
            .copied()
            .find(|&slot| slot != prism && g.s.definition_name(&g.t, slot) == PRISM.name)
            .expect("the token copy");
    assert_eq!(g.s.counters_of(token, CounterKind::Charge), 0);
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 3);
}

#[test]
fn an_artifact_creature_with_sunburst_gets_plus_one_counters() {
    let mut g = game();
    let oracle = cast_with(&mut g, &THREE_COLORS, &ORACLE);
    assert_eq!(g.s.counters_of(oracle, CounterKind::PlusOne), 3);
    assert_eq!(g.s.counters_of(oracle, CounterKind::Charge), 0);
}

/// Sunburst asks whether the object enters as a creature "ignoring any type-changing effects
/// that would affect it" (CR 702.44a), so an artifact an effect makes a creature as it enters
/// still gets charge counters.
#[test]
fn an_artifact_an_effect_makes_a_creature_still_gets_charge_counters() {
    let mut g = game();
    g.give(g.me, ANIMATOR.name, Zone::Battlefield);
    let prism = cast_with(&mut g, &THREE_COLORS, &PRISM);
    assert!(g.s.derived(prism).types.contains(Types::CREATURE));
    assert_eq!(g.s.counters_of(prism, CounterKind::Charge), 3);
    assert_eq!(g.s.counters_of(prism, CounterKind::PlusOne), 0);
}

#[test]
fn bloodthirst_counts_damage_dealt_to_an_opponent_earlier_this_turn() {
    let mut g = game();
    let them = g.them;
    let fresh = cast_with(&mut g, &[&LAND], &BERSERKER);
    assert_eq!(
        g.s.counters_of(fresh, CounterKind::PlusOne),
        0,
        "no damage yet"
    );
    ping(&mut g, Opt::Player(them));
    let thirsty = cast_with(&mut g, &[&LAND], &BERSERKER);
    assert_eq!(g.s.counters_of(thirsty, CounterKind::PlusOne), 2);
}

#[test]
fn bloodthirst_ignores_damage_to_an_opponents_planeswalker() {
    let mut g = game();
    let walker = g.give(g.them, WALKER.name, Zone::Battlefield);
    ping(&mut g, Opt::Object(walker));
    assert_eq!(g.s.counters_of(walker, CounterKind::Loyalty), 2);
    let berserker = cast_with(&mut g, &[&LAND], &BERSERKER);
    assert_eq!(g.s.counters_of(berserker, CounterKind::PlusOne), 0);
}

#[test]
fn bloodthirst_ignores_damage_prevented_to_nothing() {
    let mut g = game();
    let them = g.them;
    g.give(them, SHELTER.name, Zone::Battlefield);
    ping(&mut g, Opt::Player(them));
    assert_eq!(vellum_kernel::Number::to_i64(g.s.player(them).life()), 20);
    let berserker = cast_with(&mut g, &[&LAND], &BERSERKER);
    assert_eq!(g.s.counters_of(berserker, CounterKind::PlusOne), 0);
}

#[test]
fn bloodthirst_ignores_damage_dealt_on_an_earlier_turn() {
    let mut g = game();
    let them = g.them;
    ping(&mut g, Opt::Player(them));
    next_turn(&mut g);
    let berserker = cast_with(&mut g, &[&LAND], &BERSERKER);
    assert_eq!(g.s.counters_of(berserker, CounterKind::PlusOne), 0);
}

#[test]
fn bloodthirst_ignores_damage_dealt_to_its_controller() {
    let mut g = game();
    let me = g.me;
    ping(&mut g, Opt::Player(me));
    let berserker = cast_with(&mut g, &[&LAND], &BERSERKER);
    assert_eq!(g.s.counters_of(berserker, CounterKind::PlusOne), 0);
}

#[test]
fn spell_granted_bloodthirst_applies_only_when_opponent_was_dealt_damage() {
    let mut g = game();
    let them = g.them;
    g.give(g.me, BLOODLORD.name, Zone::Battlefield);
    let dry = cast_with(&mut g, &[&LAND], &VAMPIRE);
    assert_eq!(
        g.s.counters_of(dry, CounterKind::PlusOne),
        0,
        "no damage dealt to opponent"
    );
    ping(&mut g, Opt::Player(them));
    let fed = cast_with(&mut g, &[&LAND], &VAMPIRE);
    assert_eq!(g.s.counters_of(fed, CounterKind::PlusOne), 3);
}

#[test]
fn spell_granted_bloodthirst_stacks_with_printed_and_multiple_grants() {
    let mut g = game();
    let them = g.them;
    g.give(g.me, BLOODLORD.name, Zone::Battlefield);
    ping(&mut g, Opt::Player(them));
    let stacked = cast_with(&mut g, &[&LAND], &THIRSTY_VAMPIRE);
    assert_eq!(
        g.s.counters_of(stacked, CounterKind::PlusOne),
        4,
        "printed bloodthirst 1 + granted bloodthirst 3"
    );
    g.give(g.me, BLOODLORD.name, Zone::Battlefield);
    let doubled = cast_with(&mut g, &[&LAND], &VAMPIRE);
    assert_eq!(
        g.s.counters_of(doubled, CounterKind::PlusOne),
        6,
        "two Bloodlords grant bloodthirst 3 twice"
    );
}

#[test]
fn spell_granted_bloodthirst_ignores_non_vampires_and_expires_when_countered() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, BLOODLORD.name, Zone::Battlefield);
    ping(&mut g, Opt::Player(them));
    let goblin = cast_with(&mut g, &[&LAND], &NON_VAMPIRE);
    assert_eq!(g.s.counters_of(goblin, CounterKind::PlusOne), 0);

    // Cast Vampire, let the Bloodlord trigger resolve (granting bloodthirst 3), then counter it.
    g.give(me, LAND.name, Zone::Battlefield);
    let vamp = g.give(me, VAMPIRE.name, Zone::Hand);
    let counter = g.give(me, COUNTERSPELL.name, Zone::Hand);
    g.pick(cast(vamp));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    // Resolve the Bloodlord trigger on top of the stack while `vamp` is still on the stack.
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1, "vampire spell still on stack");
    assert_eq!(g.s.effects().len(), 1, "spell grant is active on the stack");
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Object(vamp));
    }
    settle(&mut g);
    assert_eq!(g.s.object(vamp).zone(), Zone::Graveyard);
    assert!(
        g.s.effects().is_empty(),
        "grant expires when the spell is countered"
    );
}

/// What a resolved ability gave the spell is not copied with it (see CR 707.2).
#[test]
fn a_copy_of_the_spell_does_not_gain_the_bloodthirst_given_to_the_original() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bloodlord = g.give(me, BLOODLORD.name, Zone::Battlefield);
    ping(&mut g, Opt::Player(them));
    g.give(me, LAND.name, Zone::Battlefield);
    let vampire = g.give(me, VAMPIRE.name, Zone::Hand);
    let fork = g.give(me, FORK.name, Zone::Hand);
    g.pick(cast(vampire));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    // The Bloodlord's ability resolves, and the spell is copied after that.
    g.pass_both();
    g.pick(cast(fork));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Object(vampire));
    }
    settle(&mut g);
    let token = (g.s.battlefield().iter().copied())
        .find(|&slot| {
            slot != vampire && slot != bloodlord && g.s.definition_name(&g.t, slot) == VAMPIRE.name
        })
        .expect("the copy became a token");
    assert_eq!(g.s.counters_of(token, CounterKind::PlusOne), 0);
    assert_eq!(g.s.counters_of(vampire, CounterKind::PlusOne), 3);
}

/// Counters of every kind and controller go, and each is one +1/+1 counter. The counters that a
/// player has stay.
#[test]
fn a_creature_that_takes_all_counters_counts_every_kind_and_spares_players() {
    let mut g = game();
    let mine = g.give(g.me, WALKER.name, Zone::Battlefield);
    let theirs = g.give(g.them, PRISM.name, Zone::Battlefield);
    g.s.board()
        .set_counters(mine, CounterKind::Loyalty, 3)
        .unwrap();
    g.s.board()
        .set_counters(theirs, CounterKind::Charge, 2)
        .unwrap();
    g.s.board()
        .set_counters(theirs, CounterKind::PlusOne, 1)
        .unwrap();
    let them = g.them;
    g.t.enable_starting_player_counters();
    g.s.add_player_counters(them, CounterKind::Poison, 2)
        .unwrap();
    let thief = cast_with(&mut g, &[], &THIEF);
    assert_eq!(g.s.counters_of(thief, CounterKind::PlusOne), 6);
    assert_eq!(g.s.counters(theirs).total(), 0);
    g.decide();
    assert_ne!(
        g.s.object(mine).zone(),
        Zone::Battlefield,
        "no loyalty left"
    );
    assert_eq!(g.s.player_counters(them).count(), 1);
}

/// Of two that enter at the same time, the first takes every counter, and neither takes from the
/// other, which is not on the battlefield yet.
#[test]
fn of_two_that_enter_together_one_takes_every_counter() {
    let mut g = game();
    let prism = g.give(g.them, PRISM.name, Zone::Battlefield);
    g.s.board()
        .set_counters(prism, CounterKind::Charge, 4)
        .unwrap();
    let thieves = [0, 1].map(|_| g.give(g.me, THIEF.name, Zone::Hand));
    event::move_batch(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        thieves.into_iter().collect(),
        Zone::Battlefield,
        Reason::Effect,
        event::Entry::default(),
    )
    .unwrap();
    let mut taken = thieves.map(|slot| g.s.counters_of(slot, CounterKind::PlusOne));
    taken.sort_unstable();
    assert_eq!(taken, [0, 4]);
    assert_eq!(g.s.counters(prism).total(), 0);
}
