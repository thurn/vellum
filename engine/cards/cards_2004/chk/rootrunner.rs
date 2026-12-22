// Generated from the card store by `just card header`: notes go below the end marker.
//! Rootrunner {2}{G}{G}
//! Creature — Spirit, 3/3
//!
//! {G}{G}, Sacrifice this creature: Put target land on top of its owner's library.
//! Soulshift 3 (When this creature dies, you may return target Spirit card with mana value 3 or
//! less from your graveyard to your hand.)
// End of the generated card header.
// Phase draft 485194342d20: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rootrunner
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::LAND),
            ))
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::soulshift(3),
    ])
    .card();
