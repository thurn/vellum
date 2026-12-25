//! "You may discard a card or pay {2}. When you do, ..." as an ability resolves (see CR 118.12):
//! one question over the ways its player can pay, and a way to decline. Anthropede destroys a
//! Room this way. "You may sacrifice an artifact or discard a card" offers each thing to pay with.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ANTHROPEDE: &str = names::ANTHROPEDE;
const ROOM: &str = names::GRAND_ENTRYWAY_ELEGANT_ROTUNDA;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// The player discards a card, then picks it where they have a choice.
const DISCARD: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 0 });
/// The player pays {2}.
const PAY: Action = ME.answers(DecisionKind::Mode, Pick::Number { n: 1 });
const DECLINE: Action = ME.answers(DecisionKind::Mode, Pick::Done);

/// The opponent's Room, both of its doors unlocked: `XMage` names it so by its whole name.
const THEIR_ROOM: &[Permanent] = &[Permanent::new(ROOM).doors(true, true)];

pub const PAYMENTS: &[Scenario] = &[
    Scenario::new("discarding a card destroys the Room, and the other card is kept")
        .interaction(&[ROOM])
        .hand(P0, &[ANTHROPEDE, PLAINS, ISLAND])
        .battlefield(P0, &[FOREST; 4])
        .permanents(P1, THEIR_ROOM)
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            DISCARD,
            ME.picks(ISLAND),
            Resolve,
            THEM.has(Zone::Graveyard, ROOM, 1),
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
    Scenario::new("paying {2} destroys the Room and keeps the card")
        .interaction(&[ROOM])
        .hand(P0, &[ANTHROPEDE, PLAINS])
        .battlefield(P0, &[FOREST; 6])
        .permanents(P1, THEIR_ROOM)
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            PAY,
            Resolve,
            THEM.has(Zone::Graveyard, ROOM, 1),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.tapped(FOREST, 6),
        ]),
    Scenario::new("declining to discard or pay keeps the Room")
        .interaction(&[ROOM])
        .hand(P0, &[ANTHROPEDE, PLAINS])
        .battlefield(P0, &[FOREST; 6])
        .permanents(P1, THEIR_ROOM)
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            DECLINE,
            THEM.has(Zone::Graveyard, ROOM, 0),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.tapped(FOREST, 4),
        ]),
    Scenario::new("with an empty hand the mana can still be paid")
        .interaction(&[ROOM])
        .hand(P0, &[ANTHROPEDE])
        .battlefield(P0, &[FOREST; 6])
        .permanents(P1, THEIR_ROOM)
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            PAY,
            Resolve,
            THEM.has(Zone::Graveyard, ROOM, 1),
            ME.tapped(FOREST, 6),
        ]),
    Scenario::new("with no untapped land a card can still be discarded")
        .interaction(&[ROOM])
        .hand(P0, &[ANTHROPEDE, PLAINS])
        .battlefield(P0, &[FOREST; 4])
        .permanents(P1, THEIR_ROOM)
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            DISCARD,
            Resolve,
            THEM.has(Zone::Graveyard, ROOM, 1),
            ME.has(Zone::Graveyard, PLAINS, 1),
        ]),
    // A player can't pay a cost without the resources to pay it (see CR 118.3), so nothing is
    // asked and no ability triggers.
    Scenario::new("with no card and no mana nothing is asked")
        .interaction(&[ROOM])
        .hand(P0, &[ANTHROPEDE])
        .battlefield(P0, &[FOREST; 4])
        .permanents(P1, THEIR_ROOM)
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, ROOM, 0),
            ME.controls(ANTHROPEDE, 1),
        ]),
    // The reflexive ability is removed for want of a target after the cost has been paid.
    Scenario::new("a card can be discarded with no Room to destroy")
        .hand(P0, &[ANTHROPEDE, PLAINS])
        .battlefield(P0, &[FOREST; 4])
        .actions(&[
            ME.casts(ANTHROPEDE),
            Resolve,
            Resolve,
            DISCARD,
            ME.has(Zone::Graveyard, PLAINS, 1),
        ]),
];

const RECKLESS: &str = names::RECKLESS_DETECTIVE;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// "You may sacrifice an artifact or discard a card. If you do, draw a card and this creature gets
/// +2/+0 until end of turn." The payment draws whether or not the creature is still there.
const AS_IT_ATTACKS: &[Scenario] = &[
    Scenario::new("An attacker's controller sacrifices an artifact, draws and makes it larger")
        .battlefield(P0, &[RECKLESS, THOPTER])
        .hand(P0, &[PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RECKLESS),
            ME.done_attacking(),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, THOPTER),
            ME.has(Zone::Graveyard, THOPTER, 1),
            ME.has_cards(Zone::Hand, 2),
            ME.pt(RECKLESS, 2, 3),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(RECKLESS, 0, 3),
        ]),
    Scenario::new("An attacker's controller discards a card, draws and makes it larger")
        .battlefield(P0, &[RECKLESS])
        .hand(P0, &[PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RECKLESS),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, PLAINS),
            ME.has(Zone::Graveyard, PLAINS, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            ME.pt(RECKLESS, 2, 3),
        ]),
    Scenario::new("An attacker's controller pays neither cost, and nothing happens")
        .battlefield(P0, &[RECKLESS])
        .hand(P0, &[PLAINS])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RECKLESS),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.pt(RECKLESS, 0, 3),
        ]),
    Scenario::new("The cost of an attacker that has left is still paid, and draws")
        .interaction(&[SWORDS])
        .battlefield(P0, &[RECKLESS, PLAINS])
        .hand(P0, &[SWORDS, ISLAND])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RECKLESS),
            ME.casts(SWORDS),
            Resolve,
            ME.has(Zone::Exile, RECKLESS, 1),
            Resolve,
            ME.chooses(DecisionKind::ChooseUpTo, ISLAND),
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.has(Zone::Hand, FOREST, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(ANTHROPEDE, PAYMENTS), (RECKLESS, AS_IT_ATTACKS)];
