//! Sunburst that an ability gives a spell on the stack ([CR 702.44a]), from "Whenever you cast an
//! artifact spell, it gains sunburst." and from a mana ability's "When you next cast an artifact
//! spell this turn, that spell gains sunburst.": which spell gains it, what the permanent enters
//! with, and when what was given ends.
//!
//! [CR 702.44a]: https://yawgatog.com/resources/magic-rules/#R70244a

use vellum_card::effect::build::{add_mana, delay, sequence, you};
use vellum_card::effect::grant_spell_ability;
use vellum_card::{
    Cost, CostPart, Effect, Filter, KeywordEffect, ManaColor, ManaCost, ManaSet, Objects, Players,
    Purpose, Replacement, Trigger,
};

use super::LAND;
use super::cast::{Game, ISLAND, cast};
use super::countdowns::{next_turn, settle};
use super::enters_counters::{
    ANIMATOR, COUNTERSPELL, FORK, MOUNTAIN, ORACLE, THREE_COLORS, WASTES, cast_with,
};
use crate::facade::card::{Ability, CardDef, Face, Types};
use crate::facade::ids::Slot;
use crate::facade::state::{CounterKind, Zone};
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);
const GRANT: KeywordEffect = grant_spell_ability(Objects::TriggeredOn, 0);

/// "Whenever you cast an artifact spell, it gains sunburst."
static GIVER: CardDef = vellum_card::definition::card(
    "Test Sunburst Giver",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&const { Trigger::casts(Players::You, ARTIFACT) })
                .effect(&Effect::Keyword(&GRANT)),
        ])
        .grants(&[Ability::sunburst()])],
);

/// "{T}: Add {G}. When you next cast an artifact spell this turn, that spell gains sunburst."
static ARRAY: CardDef = vellum_card::definition::card(
    "Test Array",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::mana_then(
                Cost::part(&CostPart::TAP),
                &sequence(&[add_mana(you(), ManaSet::one(ManaColor::Green)), delay(1)]),
            ),
            Ability::triggered(&const { Trigger::casts(Players::You, ARTIFACT).next_this_turn() })
                .effect(&Effect::Keyword(&GRANT)),
        ])
        .grants(&[Ability::sunburst()])],
);

/// {3}: an artifact with no abilities.
static RELIC: CardDef = vellum_card::definition::card(
    "Test Relic",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        cost: ManaCost::generic(3),
        ..Face::EMPTY
    }],
);

/// {3}: a 1/1 artifact creature with no abilities.
static GOLEM: CardDef = vellum_card::definition::card(
    "Test Golem",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        has_mana_cost: true,
        cost: ManaCost::generic(3),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// {3}: a 1/1 artifact creature. "You may have this creature enter as a copy of any artifact."
static MIMIC: CardDef = vellum_card::definition::card(
    "Test Mimic",
    &[Face {
        types: Types::ARTIFACT.union(Types::CREATURE),
        has_mana_cost: true,
        cost: ManaCost::generic(3),
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::replacing(
            &const { Replacement::enter_as_copy(&ARTIFACT, None) },
        )],
        ..Face::EMPTY
    }],
);

/// {1}: a 1/1 creature that is no artifact.
static HERMIT: CardDef = vellum_card::definition::card(
    "Test Hermit",
    &[Face {
        types: Types::CREATURE,
        has_mana_cost: true,
        cost: ManaCost::generic(1),
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &ISLAND,
    &MOUNTAIN,
    &WASTES,
    &GIVER,
    &ARRAY,
    &RELIC,
    &GOLEM,
    &MIMIC,
    &HERMIT,
    &ORACLE,
    &ANIMATOR,
    &COUNTERSPELL,
    &FORK,
]);

const DECK: &Decklist = &[
    (12, LAND.name),
    (12, ISLAND.name),
    (12, MOUNTAIN.name),
    (12, WASTES.name),
    (2, GIVER.name),
    (2, ARRAY.name),
    (3, RELIC.name),
    (2, GOLEM.name),
    (1, MIMIC.name),
    (1, HERMIT.name),
    (1, ORACLE.name),
    (1, ANIMATOR.name),
    (1, COUNTERSPELL.name),
    (1, FORK.name),
];

/// A game in which a player may tap for mana before casting anything.
fn game() -> Game {
    let taps_mana = Profile {
        taps_mana: PlayerSet::EVERYONE,
        ..Profile::EXACT
    };
    Game::with(&CARDS, DECK, taps_mana)
}

/// Taps a Test Array for its mana.
fn tap_array(g: &mut Game, array: Slot) {
    g.pick(Opt::Mana {
        slot: array,
        color: ManaColor::Green,
    });
}

/// The +1/+1 and the charge counters on a permanent.
fn sunburst(g: &Game, slot: Slot) -> (u8, u8) {
    assert_eq!(g.s.object(slot).zone(), Zone::Battlefield);
    (
        g.s.counters_of(slot, CounterKind::PlusOne),
        g.s.counters_of(slot, CounterKind::Charge),
    )
}

/// CR 702.44a: "If this object is entering as a creature, ignoring any type-changing effects that
/// would affect it, it enters with a +1/+1 counter on it for each color of mana spent to cast it.
/// Otherwise, it enters with a charge counter on it for each color of mana spent to cast it."
#[test]
fn given_sunburst_counts_the_colors_spent_on_a_spell_that_never_had_it() {
    let mut g = game();
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let golem = cast_with(&mut g, &THREE_COLORS, &GOLEM);
    assert_eq!(sunburst(&g, golem), (3, 0));
    let relic = cast_with(&mut g, &[&LAND, &LAND, &ISLAND], &RELIC);
    assert_eq!(sunburst(&g, relic), (0, 2));
    let colorless = cast_with(&mut g, &[&WASTES, &WASTES, &WASTES], &RELIC);
    assert_eq!(sunburst(&g, colorless), (0, 0));
}

/// No card of this game has sunburst of its own, so only the card that gives it has the game
/// remember the colors of mana spent.
#[test]
fn a_game_whose_only_sunburst_is_given_remembers_the_colors_spent() {
    static GIVEN_ALONE: CardTable = CardTable::new(&[&LAND, &ISLAND, &MOUNTAIN, &GIVER, &GOLEM]);
    let deck: &Decklist = &[
        (13, LAND.name),
        (13, ISLAND.name),
        (12, MOUNTAIN.name),
        (1, GIVER.name),
        (1, GOLEM.name),
    ];
    let mut g = Game::with(&GIVEN_ALONE, deck, Profile::EXACT);
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let golem = cast_with(&mut g, &THREE_COLORS, &GOLEM);
    assert_eq!(sunburst(&g, golem), (3, 0));
}

/// CR 702.44d: "If an object has multiple instances of sunburst, each one works separately."
#[test]
fn each_instance_of_sunburst_adds_its_own_counters() {
    let mut g = game();
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let printed = cast_with(&mut g, &THREE_COLORS, &ORACLE);
    assert_eq!(sunburst(&g, printed), (6, 0), "its own and the one given");
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let given_twice = cast_with(&mut g, &THREE_COLORS, &GOLEM);
    assert_eq!(sunburst(&g, given_twice), (6, 0));
}

/// The mana goes to a creature that is no artifact. The artifact spell after it gains sunburst,
/// and the one after that does not.
#[test]
fn the_next_artifact_spell_gains_sunburst_whatever_the_mana_was_spent_on() {
    let mut g = game();
    let array = g.give(g.me, ARRAY.name, Zone::Battlefield);
    tap_array(&mut g, array);
    let hermit = cast_with(&mut g, &[], &HERMIT);
    assert_eq!(sunburst(&g, hermit), (0, 0));
    let relic = cast_with(&mut g, &THREE_COLORS, &RELIC);
    assert_eq!(sunburst(&g, relic), (0, 3));
    let later = cast_with(&mut g, &THREE_COLORS, &RELIC);
    assert_eq!(sunburst(&g, later), (0, 0));
}

/// The ability that waits for the next spell is created as the mana is made, before the spell it
/// pays for becomes cast (CR 601.2i), so that spell is the next one.
#[test]
fn a_spell_paid_for_with_the_mana_gains_sunburst() {
    let mut g = game();
    g.give(g.me, ARRAY.name, Zone::Battlefield);
    let relic = cast_with(&mut g, &[&LAND, &ISLAND], &RELIC);
    assert_eq!(sunburst(&g, relic), (0, 3), "white, blue and green");
}

#[test]
fn two_mana_abilities_give_the_same_spell_sunburst_twice() {
    let mut g = game();
    let arrays = [(); 2].map(|()| g.give(g.me, ARRAY.name, Zone::Battlefield));
    for array in arrays {
        tap_array(&mut g, array);
    }
    // {G}{G} of the Arrays' and one white mana.
    let golem = cast_with(&mut g, &[&LAND], &GOLEM);
    assert_eq!(sunburst(&g, golem), (4, 0));
}

#[test]
fn a_countered_spell_was_the_next_one_cast() {
    let mut g = game();
    let me = g.me;
    let array = g.give(me, ARRAY.name, Zone::Battlefield);
    tap_array(&mut g, array);
    for land in [&LAND, &ISLAND] {
        g.give(me, land.name, Zone::Battlefield);
    }
    let relic = g.give(me, RELIC.name, Zone::Hand);
    let counter = g.give(me, COUNTERSPELL.name, Zone::Hand);
    g.pick(cast(relic));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1, "the spell has gained sunburst");
    g.pick(cast(counter));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Object(relic));
    }
    settle(&mut g);
    assert_eq!(g.s.object(relic).zone(), Zone::Graveyard);
    let later = cast_with(&mut g, &THREE_COLORS, &RELIC);
    assert_eq!(sunburst(&g, later), (0, 0));
}

#[test]
fn an_ability_that_waits_for_the_next_spell_ends_with_the_turn() {
    let mut g = game();
    let array = g.give(g.me, ARRAY.name, Zone::Battlefield);
    tap_array(&mut g, array);
    next_turn(&mut g);
    let relic = cast_with(&mut g, &THREE_COLORS, &RELIC);
    assert_eq!(sunburst(&g, relic), (0, 0));
}

/// No mana was spent to cast a copy of a spell, and what an effect gave the spell is not copied
/// (see CR 707.2).
#[test]
fn a_copy_of_the_spell_enters_with_no_counters() {
    let mut g = game();
    let me = g.me;
    g.give(me, GIVER.name, Zone::Battlefield);
    for land in THREE_COLORS {
        g.give(me, land.name, Zone::Battlefield);
    }
    let golem = g.give(me, GOLEM.name, Zone::Hand);
    let fork = g.give(me, FORK.name, Zone::Hand);
    g.pick(cast(golem));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    g.pass_both();
    g.pick(cast(fork));
    if g.current().kind == DecisionKind::Target {
        g.pick(Opt::Object(golem));
    }
    settle(&mut g);
    let token = (g.s.battlefield().iter().copied())
        .find(|&slot| slot != golem && g.s.definition_name(&g.t, slot) == GOLEM.name)
        .expect("the copy became a token");
    assert_eq!(sunburst(&g, token), (0, 0));
    assert_eq!(sunburst(&g, golem), (3, 0));
}

/// An effect that makes the artifact a creature as it enters does not decide the kind of counter
/// (CR 702.44a), and what it enters as a copy of does (see CR 614.12).
#[test]
fn the_kind_of_counter_follows_what_the_permanent_enters_as() {
    let mut g = game();
    g.give(g.me, GIVER.name, Zone::Battlefield);
    let copied = g.give(g.me, RELIC.name, Zone::Battlefield);
    for land in THREE_COLORS {
        g.give(g.me, land.name, Zone::Battlefield);
    }
    let mimic = g.give(g.me, MIMIC.name, Zone::Hand);
    g.pick(cast(mimic));
    if g.current().kind == DecisionKind::PaymentPlan {
        g.pick(Opt::Plan(0));
    }
    // The ability that gives sunburst resolves, and then the spell.
    g.pass_both();
    g.pass_both();
    assert_eq!(g.current().prompt.purpose, Purpose::EnterAsCopy);
    g.pick(Opt::Object(copied));
    settle(&mut g);
    assert!(!g.s.derived(mimic).types.contains(Types::CREATURE));
    assert_eq!(sunburst(&g, mimic), (0, 3), "it entered as no creature");

    g.give(g.me, ANIMATOR.name, Zone::Battlefield);
    let relic = cast_with(&mut g, &THREE_COLORS, &RELIC);
    assert!(g.s.derived(relic).types.contains(Types::CREATURE));
    assert_eq!(sunburst(&g, relic), (0, 3));
}
