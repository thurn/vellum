//! "Activate only during your upkeep", "during combat", "during your turn, before attackers
//! are declared": activated abilities limited to a point in the turn (see CR 602.5).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{BEAR, Game, cast, index_of};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

static GAIN: Effect = gain_life(you(), 1);

/// "{0}: You gain 1 life. Activate only during your turn, before attackers are declared." on
/// an enchantment, as Alaborn Veteran's ability.
static BEFORE_ATTACKERS: CardDef = card(
    "Test Before Attackers",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&GAIN)
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
            })])],
);

/// "{0}: You gain 1 life. Activate only during your upkeep.", as Augur il-Vec's ability.
static UPKEEP: CardDef = card(
    "Test Upkeep",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&GAIN)
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })])],
);

/// "{0}: You gain 1 life. Activate only during combat.", as Heart Wolf's ability.
static COMBAT: CardDef = card(
    "Test Combat",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&GAIN)
            .only_if(&Condition::During {
                turn: None,
                point: TurnPoint::Phase(TurnPhase::Combat),
            })])],
);

/// "{0}: You gain 1 life. Activate only during combat after blockers are declared.", as Trap
/// Runner's ability and the casting of Chaotic Strike are limited.
static AFTER_BLOCKERS: CardDef = card(
    "Test After Blockers",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::activated(Cost::NONE)
            .effect(&GAIN)
            .only_if(&Condition::During {
                turn: None,
                point: TurnPoint::AfterBlockersDeclared,
            })])],
);

/// Relentless Assault's "After this main phase, there is an additional combat phase followed
/// by an additional main phase."
static EXTRA_COMBAT: CardDef = card(
    "Test Extra Combat",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[
            Ability::spell().effect(&Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            })),
        ])],
);

static SOLDIER: CardDef = card(
    "Test Soldier",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);

/// "Create a 1/1 creature token that's tapped and attacking."
static RALLY: CardDef = card(
    "Test Rally",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&create_tokens_arriving(
            you(),
            &SOLDIER,
            Amount::Fixed(1),
            Arrival::attacking(Players::EachOpponent),
        ))])],
)
.creating(&[&SOLDIER]);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &BEFORE_ATTACKERS,
    &UPKEEP,
    &COMBAT,
    &AFTER_BLOCKERS,
    &EXTRA_COMBAT,
    &RALLY,
    &BEAR,
]);
const DECK: &[(u8, &str)] = &[
    (20, LAND.name),
    (1, BEFORE_ATTACKERS.name),
    (1, UPKEEP.name),
    (1, COMBAT.name),
    (1, AFTER_BLOCKERS.name),
    (1, BEAR.name),
    (1, RALLY.name),
    (1, EXTRA_COMBAT.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn offers(g: &mut Game, slot: Slot) -> bool {
    let d = g.current();
    let activate = Opt::Activate {
        slot,
        ability: ObjectAbility::own(0),
    };
    d.kind == DecisionKind::Priority && index_of(&d, activate).is_some()
}

/// Makes it `step` of the turn of the player `mine` says, with priority for the ability's
/// controller.
fn at(g: &mut Game, mine: bool, step: TurnStep) {
    let active = if mine { g.me } else { g.them };
    g.at(active, step);
    g.s.board().set_priority(g.me);
}

/// Plays on, passing priority and declaring no attackers, until the end step of this turn,
/// and says for each step in which the ability's controller first gets priority with an
/// empty stack the step and whether `slot`'s ability is offered then.
fn play_on(g: &mut Game, slot: Slot) -> Vec<(TurnStep, bool)> {
    let mut seen = Vec::new();
    for _ in 0..1000 {
        let d = g.current();
        let step = g.s.turn().step();
        if d.kind == DecisionKind::Priority
            && g.s.stack().is_empty()
            && seen.last().is_none_or(|&(s, _)| s != step)
        {
            seen.push((step, offers(g, slot)));
        }
        if step == TurnStep::End {
            return seen;
        }
        g.choose(Choice(0));
    }
    panic!("the turn never ended: {seen:?}");
}

#[test]
fn before_attackers_is_offered_only_in_your_turn_before_the_declare_attackers_step() {
    let mut g = game();
    let slot = g.give(g.me, BEFORE_ATTACKERS.name, Zone::Battlefield);
    let seen = play_on(&mut g, slot);
    assert_eq!(
        seen,
        [
            (TurnStep::PrecombatMain, true),
            (TurnStep::BeginningOfCombat, true),
            (TurnStep::DeclareAttackers, false),
            (TurnStep::EndOfCombat, false),
            (TurnStep::PostcombatMain, false),
            (TurnStep::End, false),
        ]
    );
    // Not in the opponent's turn, before attackers are declared.
    at(&mut g, false, TurnStep::PrecombatMain);
    assert!(!offers(&mut g, slot));
}

/// Alaborn Veteran's ruling (2013-09-20): "If a turn has multiple combat phases, the ability
/// can only be activated before the beginning of the declare attackers step of the first
/// combat phase in that turn."
#[test]
fn before_attackers_ends_with_the_first_combat_of_a_turn_with_an_extra_combat() {
    let mut g = game();
    let slot = g.give(g.me, BEFORE_ATTACKERS.name, Zone::Battlefield);
    let extra = g.give(g.me, EXTRA_COMBAT.name, Zone::Hand);
    g.pick(cast(extra));
    g.pass_both();
    assert!(offers(&mut g, slot), "in the main phase after it resolves");
    let seen = play_on(&mut g, slot);
    let beginnings: Vec<_> = (seen.iter())
        .filter(|&&(step, _)| step == TurnStep::BeginningOfCombat)
        .map(|&(_, offered)| offered)
        .collect();
    assert_eq!(beginnings, [true, false], "the steps played: {seen:?}");
}

#[test]
fn during_your_upkeep_is_offered_only_in_your_upkeep() {
    let mut g = game();
    let slot = g.give(g.me, UPKEEP.name, Zone::Battlefield);
    let cases = [
        (true, TurnStep::Upkeep, true),
        (true, TurnStep::Draw, false),
        (true, TurnStep::PrecombatMain, false),
        (false, TurnStep::Upkeep, false),
    ];
    for (mine, step, offered) in cases {
        at(&mut g, mine, step);
        assert_eq!(offers(&mut g, slot), offered, "mine {mine}, {step:?}");
    }
}

#[test]
fn during_combat_is_offered_in_every_combat_step_of_either_turn() {
    let mut g = game();
    let slot = g.give(g.me, COMBAT.name, Zone::Battlefield);
    for step in TurnStep::ALL {
        let combat = TurnPhase::of(step) == TurnPhase::Combat;
        for mine in [true, false] {
            // No player gets priority in the untap or cleanup step.
            if matches!(step, TurnStep::Untap | TurnStep::Cleanup) {
                continue;
            }
            at(&mut g, mine, step);
            assert_eq!(offers(&mut g, slot), combat, "mine {mine}, {step:?}");
        }
    }
}

/// Attacks with `bear` in the first combat of the turn if it can, then plays on as [`play_on`].
fn attack_and_play_on(g: &mut Game, bear: Slot, slot: Slot) -> Vec<(TurnStep, bool)> {
    for _ in 0..1000 {
        if g.current().kind == DecisionKind::Attacker {
            g.pick(Opt::attack(bear));
            return play_on(g, slot);
        }
        g.choose(Choice(0));
    }
    panic!("no attack was offered");
}

/// See CR 508.8: "If no creatures are declared as attackers or put onto the battlefield
/// attacking, skip the declare blockers and combat damage steps." Blockers are then never
/// declared, so the end of combat step does not come after it.
#[test]
fn after_blockers_is_offered_only_in_a_combat_that_had_a_declare_blockers_step() {
    let mut g = game();
    let slot = g.give(g.me, AFTER_BLOCKERS.name, Zone::Battlefield);
    let seen = play_on(&mut g, slot);
    assert!(
        seen.contains(&(TurnStep::EndOfCombat, false)),
        "the steps played: {seen:?}"
    );
    assert!(
        seen.iter().all(|&(_, offered)| !offered),
        "the steps played: {seen:?}"
    );

    let mut g = game();
    let slot = g.give(g.me, AFTER_BLOCKERS.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let seen = attack_and_play_on(&mut g, bear, slot);
    assert_eq!(
        seen,
        [
            (TurnStep::DeclareAttackers, false),
            (TurnStep::DeclareBlockers, true),
            (TurnStep::CombatDamage, true),
            (TurnStep::EndOfCombat, true),
            (TurnStep::PostcombatMain, false),
            (TurnStep::End, false),
        ]
    );
}

/// Chaotic Strike's ruling (2013-09-20): "If a turn has multiple combat phases, this spell can be
/// cast during any of them as long as it's after the beginning of that phase's Declare Blockers
/// Step." The second combat here has no attackers, so nothing is offered in it.
#[test]
fn after_blockers_starts_anew_in_each_combat_of_the_turn() {
    let mut g = game();
    let slot = g.give(g.me, AFTER_BLOCKERS.name, Zone::Battlefield);
    let bear = g.give(g.me, BEAR.name, Zone::Battlefield);
    let extra = g.give(g.me, EXTRA_COMBAT.name, Zone::Hand);
    g.pick(cast(extra));
    g.pass_both();
    let seen = attack_and_play_on(&mut g, bear, slot);
    let combat: Vec<_> = (seen.into_iter())
        .filter(|&(step, _)| TurnPhase::of(step) == TurnPhase::Combat)
        .collect();
    assert_eq!(
        combat,
        [
            (TurnStep::DeclareAttackers, false),
            (TurnStep::DeclareBlockers, true),
            (TurnStep::CombatDamage, true),
            (TurnStep::EndOfCombat, true),
            (TurnStep::BeginningOfCombat, false),
            (TurnStep::DeclareAttackers, false),
            (TurnStep::EndOfCombat, false),
        ]
    );
}

/// A creature put onto the battlefield attacking also makes the declare blockers step happen (see
/// CR 508.8), and the end of combat step still comes after it once that creature has left.
#[test]
fn after_blockers_lasts_when_the_only_creature_put_in_attacking_has_left() {
    let mut g = game();
    let slot = g.give(g.me, AFTER_BLOCKERS.name, Zone::Battlefield);
    let rally = g.give(g.me, RALLY.name, Zone::Hand);
    while g.s.turn().step() != TurnStep::DeclareAttackers || g.current().player != g.me {
        g.choose(Choice(0));
    }
    g.pick(cast(rally));
    g.pass_both();
    while g.s.turn().step() != TurnStep::DeclareBlockers {
        g.choose(Choice(0));
    }
    let soldier = (g.s.battlefield().iter().copied())
        .find(|&permanent| g.s.object(permanent).is_attacking())
        .expect("the token attacks");
    g.s.move_object(&mut Sink::off(), soldier, Zone::Graveyard, Place::Top)
        .unwrap();
    let seen = play_on(&mut g, slot);
    assert!(
        seen.contains(&(TurnStep::EndOfCombat, true)),
        "the steps played: {seen:?}"
    );
}
