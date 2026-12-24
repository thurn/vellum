// Generated from the card store by `just card header`: notes go below the end marker.
//! Relm's Sketching {2}{U}{U}
//! Sorcery
//!
//! Create a token that's a copy of target artifact, creature, or land.
// End of the generated card header.
// Provisional (unread 878bd2c197e4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelmsSketching
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::LAND),
            ]),
        ))
        .effect(&create_copy(you(), target()))])
    .card();
