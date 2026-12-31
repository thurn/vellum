//! What each player noted during a booster draft ([CR 905.2c]), read in a game with several
//! players: each permanent reads the notes of the player who controls it.
//!
//! [CR 905.2c]: https://yawgatog.com/resources/magic-rules/#R9052c

use vellum_card::{DecisionKind, DraftNotes, Subtype, Zone};
use vellum_scenario::{P0, P1, P2, P3, Scenario};
use vellum_scenario_types::{Player, Resolve};

use crate::{names, props};

const VANGUARD: &str = names::PALIANO_VANGUARD;
/// A Bear, 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// An artifact creature with mana value 0.
const ORNITHOPTER: &str = props::COLORLESS_CREATURE.card;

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

const CALLER: &str = names::CALLER_OF_THE_UNTAMED;

/// The cards a player exiled before the game for their Callers of the Untamed.
const fn exiled(cards: &'static [&'static str]) -> DraftNotes {
    DraftNotes {
        card: CALLER,
        exiled: cards,
        ..DraftNotes::NONE
    }
}

/// The cards that each of four players exiled before the game.
const EXILED_BY_FOUR: &[Scenario] = &[Scenario::new(
    "Each of four players' Callers of the Untamed copies a card that player exiled",
)
.seats(4)
.noted_draft(P0, &[exiled(&[BEARS])])
.noted_draft(P2, &[exiled(&[ORNITHOPTER, BEARS])])
.battlefield(P0, &[CALLER, names::FOREST, names::FOREST])
.battlefield(P1, &[CALLER, names::FOREST, names::FOREST])
.battlefield(P2, &[CALLER, names::FOREST, names::FOREST])
.actions(&[
    Player(P0).activates(CALLER, 1),
    Resolve,
    Player(P0).controls(BEARS, 1),
    Player(P0).passes(),
    Player(P2).activates(CALLER, 1),
    Player(P2).chooses(DecisionKind::ChooseObject, ORNITHOPTER),
    Player(P2).controls(ORNITHOPTER, 1),
    Player(P0).has(Zone::Exile, BEARS, 1),
    Player(P1).controls(BEARS, 0),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(VANGUARD, TYPES_OF_FOUR), (CALLER, EXILED_BY_FOUR)];
