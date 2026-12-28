// Generated from the card store by `just card header`: notes go below the end marker.
//! Echoing Decay {1}{B}
//! Instant
//!
//! Target creature and all other creatures with the same name as that creature get -2/-2 until end
//! of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::SameNameAs(&THAT),
])));

pub static CARD: CardDef = Printed::EchoingDecay
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            Objects::And(&THAT, &OTHERS),
            &[Modification::ModifyPt(-2, -2)],
            Duration::EndOfTurn,
        ))])
    .card();
