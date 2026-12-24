// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Edict {4}{W}
//! Sorcery
//!
//! Exile target creature or enchantment.
// End of the generated card header.
// Provisional (unread 2d90dd823e84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicEdict
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&exile(target()))])
    .card();
