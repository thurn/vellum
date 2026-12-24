// Generated from the card store by `just card header`: notes go below the end marker.
//! Befoul {2}{B}{B}
//! Sorcery
//!
//! Destroy target land or nonblack creature. It can't be regenerated.
// End of the generated card header.
// Provisional (unread 02349bfb669e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Befoul
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::LAND),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Colors(Colors::BLACK)),
                ]),
            ]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();
