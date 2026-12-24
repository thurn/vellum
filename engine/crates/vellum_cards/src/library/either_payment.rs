//! "You may discard a card or pay {2}. When you do, ..." as an ability resolves (see CR 118.12):
//! one question over the ways its player can pay, and a way to decline. Anthropede destroys a
//! Room this way.

use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::names;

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

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ANTHROPEDE, PAYMENTS)];
