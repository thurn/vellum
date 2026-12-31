//! What each player noted during a booster draft ([CR 905.2c]), read in a game with several
//! players: each permanent reads the notes of the player who controls it.
//!
//! [CR 905.2c]: https://yawgatog.com/resources/magic-rules/#R9052c

use vellum_card::{DraftNotes, Subtype};
use vellum_scenario::{P0, P1, P2, P3, Scenario};
use vellum_scenario_types::Player;

use crate::{names, props};

const VANGUARD: &str = names::PALIANO_VANGUARD;
/// A Bear, 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;

const fn noted(creature_types: &'static [Subtype]) -> DraftNotes {
    DraftNotes {
        card: VANGUARD,
        creature_types,
        ..DraftNotes::NONE
    }
}

/// The creature types that each of four players noted.
const TYPES_OF_FOUR: &[Scenario] =
    &[
        Scenario::new("Each of four players' Paliano Vanguards reads that player's own notes")
            .seats(4)
            .noted_draft(P0, &[noted(&[Subtype::Bear])])
            .noted_draft(P1, &[noted(&[Subtype::Soldier])])
            .noted_draft(P3, &[noted(&[Subtype::Goblin, Subtype::Bear])])
            .battlefield(P0, &[VANGUARD, BEARS])
            .battlefield(P1, &[VANGUARD, BEARS])
            .battlefield(P2, &[VANGUARD, BEARS])
            .battlefield(P3, &[VANGUARD, VANGUARD, BEARS])
            .actions(&[
                Player(P0).pt(BEARS, 3, 3),
                Player(P1).pt(BEARS, 2, 2),
                Player(P2).pt(BEARS, 2, 2),
                Player(P3).pt(BEARS, 4, 4),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(VANGUARD, TYPES_OF_FOUR)];
