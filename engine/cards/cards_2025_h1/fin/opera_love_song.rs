// Generated from the card store by `just card header`: notes go below the end marker.
//! Opera Love Song {1}{R}
//! Instant
//!
//! Choose one —
//! • Exile the top two cards of your library. You may play those cards until your next end step.
//! • One or two target creatures each get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OperaLoveSong
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 2)),
                permit_cast(
                    you(),
                    those(),
                    Duration::UntilYourNextEndStep,
                    CastTerms::PLAIN.played(),
                ),
            ]),
            &[],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 0)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature().range(1, 2)],
        ),
    ]))])
    .card();
