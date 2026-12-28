// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel Vision {5}{U}
//! Sorcery
//!
//! Choose a card name. Target player reveals cards from the top of their library until a card with
//! that name is revealed. If it is, that player puts the rest of the revealed cards into their
//! graveyard and puts the card with the chosen name on top of their library. Otherwise, the player
//! shuffles.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards the target player revealed that are still in their library.
const REVEALED: Objects = Objects::RevealedBy(&target_player());

pub static CARD: CardDef = Printed::TunnelVision
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            choose_value(you(), ChosenKind::CardName),
            reveal_until(target_player(), Filter::Chosen(ChosenKind::CardName)),
            if_else(
                Condition::HasChosenName(Objects::LastOfThose),
                &sequence(&[
                    put_into_graveyard(Objects::Matching(
                        &REVEALED,
                        Filter::Not(&Filter::Chosen(ChosenKind::CardName)),
                    )),
                    put_into_library(REVEALED, LibraryPosition::Top),
                ]),
                &shuffle(target_player()),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
