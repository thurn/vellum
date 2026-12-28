// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Courage {1}{G}
//! Instant
//!
//! Target creature and all other creatures with the same name as that creature get +2/+2 until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EchoingCourage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            Objects::And(
                &target(),
                &Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::SameNameAs(&target()),
                ]))),
            ),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        ))])
    .card();
