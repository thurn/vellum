// Generated from the card store by `just card header`: notes go below the end marker.
//! Raze the Effigy {R}
//! Instant
//!
//! Choose one —
//! • Destroy target artifact.
//! • Target attacking creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (unread 2cb78b68e8a4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RazeTheEffigy
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            )],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            )],
        ),
    ]))])
    .card();
