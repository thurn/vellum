// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Denial {1}{U}{U}
//! Instant
//!
//! Counter target creature or sorcery spell.
// End of the generated card header.
// Provisional (unread 2770076893a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticDenial
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::SORCERY),
            ]),
        ))
        .effect(&counter(target()))])
    .card();
