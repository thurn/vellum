// Generated from the card store by `just card header`: notes go below the end marker.
//! Banishment Decree {3}{W}{W}
//! Instant
//!
//! Put target artifact, creature, or enchantment on top of its owner's library.
// End of the generated card header.
// Phase draft 8a756b7f2505: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanishmentDecree
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&put_into_library(target(), LibraryPosition::Top))])
    .card();
