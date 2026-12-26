// Generated from the card store by `just card header`: notes go below the end marker.
//! Phalanx Tactics {1}{W}
//! Instant
//!
//! Target creature you control gets +2/+1 until end of turn. Each other creature you control gets
//! +1/+1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhalanxTactics
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::ModifyPt(2, 1)],
                Duration::EndOfTurn,
            ),
            modify(
                permanents(Filter::All(&[
                    creature_you_control(),
                    Filter::Not(&Filter::OneOf(&target())),
                ])),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
