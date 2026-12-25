// Generated from the card store by `just card header`: notes go below the end marker.
//! Seize Opportunity {2}{R}
//! Instant
//!
//! Choose one —
//! • Exile the top two cards of your library. Until the end of your next turn, you may play those
//! cards.
//! • Up to two target creatures each get +2/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeizeOpportunity
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        spree: false,
        escalate: ManaCost::NONE,
        shared: None,
        modes: &[
            Mode::new(
                &sequence(&[
                    exile(top_of_library(&you(), 2)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfYourNextTurn,
                        CastTerms::PLAIN.played(),
                    ),
                ]),
                &[],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 1)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::up_to(2, TargetKind::Permanent, creature())],
            ),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
