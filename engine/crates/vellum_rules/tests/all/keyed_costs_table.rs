//! The ways to cast a spell that the `CostKeyword` table names: spectacle, surge, web-slinging
//! and jump-start, each on a test-only card.

use vellum_card::effect::build::{counter, deal_damage_to, gain_life, lose_life, target};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{
    Ability, CardDef, CastingOption, Castings, CostKeyword, Face, FaceIx, ManaCost, Players,
    TargetKind, TargetSpec, Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

/// "Spectacle {1}"
static SPECTACLE: CardDef = vellum_card::card(
    "Test Spectacle",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[CastingOption::keyed(
            CostKeyword::Spectacle,
            ManaCost::generic(1),
        )],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Surge {1}"
static SURGE: CardDef = vellum_card::card(
    "Test Surge",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[CastingOption::keyed(
            CostKeyword::Surge,
            ManaCost::generic(1),
        )],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// Both "Spectacle {1}" and "Surge {1}".
static BOTH: CardDef = vellum_card::card(
    "Test Spectacle Surge",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(4),
        casting: &[
            CastingOption::keyed(CostKeyword::Spectacle, ManaCost::generic(1)),
            CastingOption::keyed(CostKeyword::Surge, ManaCost::generic(1)),
        ],
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A 2/2 creature that costs {4}, with "Web-slinging {1}".
static SLINGER: CardDef = vellum_card::card(
    "Test Web-Slinger",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(4),
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::keyed(
            CostKeyword::WebSlinging,
            ManaCost::generic(1),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A vanilla 2/2 for {1}.
static BEAR: CardDef = vellum_card::card(
    "Test Keyed Bear",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// A sorcery for {1} with jump-start that makes each opponent lose 1 life.
static JUMP: CardDef = vellum_card::card(
    "Test Jump-Start",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::generic(1),
        casting: &[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)],
        abilities: &[Ability::spell().effect(&lose_life(Players::EachOpponent, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Free sorceries: one deals 1 damage to each opponent, one gives each opponent 5 life, one
/// makes its caster lose 1 life, and one does nothing.
static PING: CardDef = vellum_card::card(
    "Test Keyed Ping",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&deal_damage_to(Players::EachOpponent, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static HEAL: CardDef = vellum_card::card(
    "Test Keyed Heal",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&gain_life(Players::EachOpponent, 5))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static SELF_PING: CardDef = vellum_card::card(
    "Test Keyed Self Ping",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell().effect(&lose_life(Players::You, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static NOTHING: CardDef = vellum_card::card(
    "Test Keyed Nothing",
    &[Face {
        types: Types::SORCERY,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Counter target spell." for {0}.
static COUNTER: CardDef = vellum_card::card(
    "Test Keyed Counter",
    &[Face {
        types: Types::INSTANT,
        cost: ManaCost::NONE,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&counter(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SPECTACLE, &SURGE, &BOTH, &SLINGER, &BEAR, &JUMP, &PING, &HEAL, &SELF_PING, &NOTHING,
    &COUNTER,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (1, "Test Spectacle"),
    (1, "Test Surge"),
    (1, "Test Spectacle Surge"),
    (1, "Test Web-Slinger"),
    (4, "Test Keyed Bear"),
    (1, "Test Jump-Start"),
    (1, "Test Keyed Ping"),
    (1, "Test Keyed Heal"),
    (1, "Test Keyed Self Ping"),
    (2, "Test Keyed Nothing"),
    (1, "Test Keyed Counter"),
];

/// A cast of `slot` with the options `costs` of its face.
const fn with(slot: Slot, costs: Castings) -> Opt {
    Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs,
    }
}

/// The first option the face lists, its one keyed way.
const KEYED: Castings = Castings::only(0);

/// A game where P0 has one land, so that a {4} spell is cast only for a keyed cost of {1}.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    g
}

/// Whether `slot` is offered for the cast `costs`.
fn offered(g: &mut Game, slot: Slot, costs: Castings) -> bool {
    index_of(&g.current(), with(slot, costs)).is_some()
}

/// Answers each decision of the cast with its first candidate until its caster has priority.
fn finish_casting(g: &mut Game) {
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
}

/// Casts and resolves the free sorcery `name` for `player`.
fn cast_free(g: &mut Game, name: &str) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    finish_casting(g);
    g.pass_both();
}

#[test]
fn spectacle_is_offered_after_a_loss_of_life_even_when_more_was_gained() {
    let mut g = game();
    let spell = g.give(g.me, SPECTACLE.name, Zone::Hand);
    assert!(!offered(&mut g, spell, KEYED), "no opponent lost life");
    cast_free(&mut g, PING.name);
    cast_free(&mut g, HEAL.name);
    assert_eq!(g.s.player(g.them).life(), 24);
    // The condition counts life lost, not a net drop over the turn.
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn spectacle_is_not_offered_when_only_its_caster_lost_life() {
    let mut g = game();
    let spell = g.give(g.me, SPECTACLE.name, Zone::Hand);
    cast_free(&mut g, SELF_PING.name);
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn surge_is_offered_only_after_another_spell_of_its_caster_this_turn() {
    let mut g = game();
    let spell = g.give(g.me, SURGE.name, Zone::Hand);
    // The spell itself is not counted: it is not cast yet as its costs are proposed.
    assert!(!offered(&mut g, spell, KEYED));
    cast_free(&mut g, NOTHING.name);
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
}

#[test]
fn an_opponents_spell_does_not_enable_surge() {
    let mut g = game();
    let spell = g.give(g.me, SURGE.name, Zone::Hand);
    // The opponent casts a spell this turn, then P0 has priority in their main phase again.
    g.main(g.them);
    let theirs = g.give(g.them, NOTHING.name, Zone::Hand);
    g.pick(cast(theirs));
    finish_casting(&mut g);
    g.pass_both();
    g.at(g.me, TurnStep::PrecombatMain);
    assert!(!offered(&mut g, spell, KEYED));
}

#[test]
fn spectacle_and_surge_are_never_paid_together() {
    let mut g = game();
    let spell = g.give(g.me, BOTH.name, Zone::Hand);
    cast_free(&mut g, PING.name);
    // Both conditions hold: either way is offered, but not both at once (see CR 118.9a).
    assert!(offered(&mut g, spell, Castings::only(0)));
    assert!(offered(&mut g, spell, Castings::only(1)));
    assert!(!offered(&mut g, spell, Castings::only(0).with(1)));
}

#[test]
fn web_slinging_returns_a_tapped_creature_and_needs_one() {
    let mut g = game();
    let spell = g.give(g.me, SLINGER.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let other = g.give(g.me, BEAR.name, Zone::Battlefield);
    assert!(!offered(&mut g, spell, KEYED), "no tapped creature");
    g.s.board().set_tapped(bear, true);
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    // The tapped creature returns; the untapped one stays.
    assert_eq!(g.s.object(bear).zone(), Zone::Hand);
    assert_eq!(g.s.object(other).zone(), Zone::Battlefield);
    g.pass_both();
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
}

#[test]
fn jump_start_casts_from_the_graveyard_by_discarding_and_exiles_the_card() {
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Graveyard);
    assert!(!offered(&mut g, spell, KEYED), "no card to discard");
    let discarded = g.give(g.me, BEAR.name, Zone::Hand);
    assert!(offered(&mut g, spell, KEYED));
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Stack);
    assert_eq!(g.s.object(discarded).zone(), Zone::Graveyard);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 19);
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn a_jump_started_spell_that_is_countered_is_exiled() {
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Hand);
    let answer = g.give(g.them, COUNTER.name, Zone::Hand);
    g.pick(with(spell, KEYED));
    finish_casting(&mut g);
    // P0 passes; P1 counters the spell.
    g.choose(Choice(0));
    g.pick(cast(answer));
    finish_casting(&mut g);
    g.pass_both();
    assert_eq!(g.s.player(g.them).life(), 20, "the spell didn't resolve");
    assert_eq!(g.s.object(spell).zone(), Zone::Exile);
}

#[test]
fn jump_start_keeps_sorcery_timing_and_is_not_offered_from_the_hand() {
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Hand);
    g.give(g.me, BEAR.name, Zone::Hand);
    assert!(
        !offered(&mut g, spell, KEYED),
        "jump-start casts from a graveyard"
    );
    let mut g = game();
    let spell = g.give(g.me, JUMP.name, Zone::Graveyard);
    g.give(g.me, BEAR.name, Zone::Hand);
    g.at(g.me, TurnStep::Upkeep);
    assert!(
        !offered(&mut g, spell, KEYED),
        "a sorcery outside a main phase"
    );
}
