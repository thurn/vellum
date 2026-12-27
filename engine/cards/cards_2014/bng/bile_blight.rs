// Generated from the card store by `just card header`: notes go below the end marker.
//! Bile Blight {B}{B}
//! Instant
//!
//! Target creature and all other creatures with the same name as that creature get -3/-3 until end
//! of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THAT: Objects = target();
const OTHERS: Objects = Objects::Other(&permanents(Filter::All(&[
    creature(),
    Filter::SameNameAs(&THAT),
])));

pub static CARD: CardDef = Printed::BileBlight
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&modify(
            Objects::And(&THAT, &OTHERS),
            &[Modification::ModifyPt(-3, -3)],
            Duration::EndOfTurn,
        ))])
    .card();
