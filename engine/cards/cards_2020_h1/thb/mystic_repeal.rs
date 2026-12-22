// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Repeal {G}
//! Instant
//!
//! Put target enchantment on the bottom of its owner's library.
// End of the generated card header.
// Phase draft d551b4bc44f4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticRepeal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ENCHANTMENT),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Bottom))])
    .card();
