// Generated from the card store by `just card header`: notes go below the end marker.
//! Foul Renewal {3}{B}
//! Instant
//!
//! Return target creature card from your graveyard to your hand. Target creature gets -X/-X until
//! end of turn, where X is the toughness of the card returned this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoulRenewal
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::creature(),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            // The toughness of the card returned, which is none where the first target was
            // illegal.
            modify(
                nth_target(1),
                &[Modification::minus_pt_by(
                    &Amount::Toughness(those()),
                    &Amount::Toughness(those()),
                )],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
