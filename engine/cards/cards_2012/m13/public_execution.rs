// Generated from the card store by `just card header`: notes go below the end marker.
//! Public Execution {5}{B}
//! Instant
//!
//! Destroy target creature an opponent controls. Each other creature that player controls gets
//! -2/-0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PublicExecution
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            destroy(target()),
            modify(
                permanents_controlled_by(
                    &Players::ControllerOf(target()),
                    Filter::All(&[creature(), Filter::Not(&Filter::OneOf(&target()))]),
                ),
                &[Modification::ModifyPt(-2, 0)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
