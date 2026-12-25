// Generated from the card store by `just card header`: notes go below the end marker.
//! Pippin's Bravery {G}
//! Instant
//!
//! You may sacrifice a Food. If you do, target creature gets +4/+4 until end of turn. Otherwise,
//! that creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PippinsBravery
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Subtype(Subtype::Food), 1),
            ),
            if_else(
                Condition::Did,
                &modify(
                    target(),
                    &[Modification::ModifyPt(4, 4)],
                    Duration::EndOfTurn,
                ),
                &modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();
