// Generated from the card store by `just card header`: notes go below the end marker.
//! Relm's Sketching {2}{U}{U}
//! Sorcery
//!
//! Create a token that's a copy of target artifact, creature, or land.
// End of the generated card header.
// Phase draft 878bd2c197e4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
