// Generated from the card store by `just card header`: notes go below the end marker.
//! Word of Binding {X}{B}{B}
//! Sorcery
//!
//! Tap X target creatures.
// End of the generated card header.
// Provisional (unread 348c1aa5207f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordOfBinding
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly_x(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
