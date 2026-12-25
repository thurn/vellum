//! A guess at the kind of the top card of a library, and a control change that removes a creature
//! from combat: Gollum, Scheming Guide and Bill Ferny, Bree Swindler.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::tokens::TREASURE_TOKEN;
use crate::{names, props};

const GOLLUM: &str = names::GOLLUM_SCHEMING_GUIDE;
const BILL: &str = names::BILL_FERNY_BREE_SWINDLER;
/// A Horse.
const HORSE: &str = names::TARPAN;
/// A 2/1.
const THEIRS: &str = props::VANILLA.card;

/// "If they guessed right, remove Gollum from combat. Otherwise, you draw a card and Gollum
/// can't be blocked this turn." Both top cards are Forests, so their order is not asked.
const GUESSES: &[Scenario] = &[
    Scenario::new("Gollum leaves combat when the opponent guesses the top card")
        .battlefield(P0, &[GOLLUM])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.attacks_with(GOLLUM),
            Resolve,
            ME.yes(),
            THEM.yes(),
            ME.has_cards(Zone::Hand, 0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Gollum draws and can't be blocked when the guess is wrong")
        .battlefield(P0, &[GOLLUM])
        .battlefield(P1, &[THEIRS])
        .library(P0, &[names::FOREST, names::FOREST])
        .actions(&[
            ME.attacks_with(GOLLUM),
            Resolve,
            ME.no(),
            THEM.yes(),
            ME.has_cards(Zone::Hand, 1),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
];

/// "Target opponent gains control of target Horse you control. If they do, remove Bill Ferny
/// from combat and create three Treasure tokens."
const GIVES_A_HORSE: &[Scenario] = &[Scenario::new("Bill Ferny sells a Horse and leaves combat")
    .interaction(&[HORSE])
    .battlefield(P0, &[BILL, HORSE])
    .battlefield(P1, &[THEIRS])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BILL),
        ME.answers(DecisionKind::Attacker, Pick::Done),
        THEM.chooses(DecisionKind::Blocker, THEIRS),
        ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
        Resolve,
        THEM.controls(HORSE, 1),
        ME.controls(TREASURE_TOKEN, 3),
        advance_to(1, TurnStep::PostcombatMain),
        ME.controls(BILL, 1),
        THEM.controls(THEIRS, 1),
    ])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GOLLUM, GUESSES), (BILL, GIVES_A_HORSE)];
