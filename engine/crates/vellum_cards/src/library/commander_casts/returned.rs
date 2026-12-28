//! A commander that an effect puts onto the battlefield from the command zone for a turn, and
//! returns there ([`vellum_card::Bring::IntoCommandZone`]), as Hellkite Courser does.

use vellum_card::TurnStep;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{GameFormat, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

pub(super) const COURSER: &str = names::HELLKITE_COURSER;
const UNSUMMON: &str = names::UNSUMMON;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const MINE: &str = props::VANILLA.card;
/// P0's second commander, in the scenarios of two.
const OTHER: &str = props::GREEN_CREATURE.card;
const THEIRS: &str = props::FLIER.card;

/// P0's turn in a Commander game of three, with Hellkite Courser to cast.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[MINE])
    .command_zone(P1, &[THEIRS])
    .command_zone(P2, &[THEIRS])
    .hand(P0, &[COURSER])
    .battlefield(P0, &[MOUNTAIN; 6]);

pub(super) const SCENARIOS: &[Scenario] = &[
    POD.titled("Hellkite Courser's commander attacks and returns to the command zone")
        .actions(&[
            ME.casts(COURSER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.controls(MINE, 1),
            ME.has(Zone::Command, MINE, 0),
            THEM.has(Zone::Command, THEIRS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MINE),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(MINE, 0),
            ME.has(Zone::Command, MINE, 1),
        ]),
    POD.titled("Hellkite Courser may leave the commander in the command zone")
        .actions(&[
            ME.casts(COURSER),
            Resolve,
            Resolve,
            ME.no(),
            ME.has(Zone::Command, MINE, 1),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    POD.titled("Hellkite Courser takes one of two commanders and returns only that one")
        .command_zone(P0, &[MINE, OTHER])
        .actions(&[
            ME.casts(COURSER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(OTHER),
            ME.has(Zone::Command, MINE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Command, OTHER, 1),
            ME.has(Zone::Command, MINE, 1),
        ]),
    POD.titled("the commander returns to the command zone though Hellkite Courser has left")
        .interaction(&[UNSUMMON])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(COURSER),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.casts(UNSUMMON),
            THEM.targets(COURSER),
            ME.controls(COURSER, 0),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Command, MINE, 1),
        ]),
    // "You'll return the commander to the command zone only if it's still on the battlefield as the
    // delayed triggered ability resolves. If it's in another zone, it will stay where it is."
    POD.titled("a commander that went to its owner's hand stays there")
        .interaction(&[UNSUMMON])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(COURSER),
            Resolve,
            Resolve,
            ME.yes(),
            THEM.casts(UNSUMMON),
            THEM.targets(MINE),
            Resolve,
            ME.no(),
            ME.has(Zone::Hand, MINE, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Hand, MINE, 1),
            ME.has(Zone::Command, MINE, 0),
        ]),
];
