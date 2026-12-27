// Generated from the card store by `just card header`: notes go below the end marker.
//! Avenging Arrow {2}{W}
//! Instant
//!
//! Destroy target creature that dealt damage this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvengingArrow
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageAsSourceThisTurn,
        ])))
        .effect(&destroy(target()))])
    .card();
