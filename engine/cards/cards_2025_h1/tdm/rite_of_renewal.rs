// Generated from the card store by `just card header`: notes go below the end marker.
//! Rite of Renewal {3}{G}
//! Sorcery
//!
//! Return up to two target permanent cards from your graveyard to your hand. Target player shuffles
//! up to four target cards from their graveyard into their library. Exile Rite of Renewal.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiteOfRenewal
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::PERMANENT), yours()]),
            ),
            TargetSpec::one(TargetKind::Player, Filter::Any),
            TargetSpec::up_to(4, TargetKind::GraveyardCard, Filter::Any).owned_by_target(1),
        ])
        .effect(&sequence(&[
            return_to_hand(nth_target(0)),
            shuffle_into(nth_target_player(1), nth_target(2)),
            exile(this()),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
