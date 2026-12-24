// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Repeal {G}
//! Instant
//!
//! Put target enchantment on the bottom of its owner's library.
// End of the generated card header.
// Provisional (unread d551b4bc44f4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticRepeal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
