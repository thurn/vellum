// Generated from the card store by `just card header`: notes go below the end marker.
//! Desecrated Earth {4}{B}
//! Sorcery
//!
//! Destroy target land. Its controller discards a card.
// End of the generated card header.
// Phase draft 15fd18c7ad9a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesecratedEarth
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            discard(controller_of(target()), 1),
        ]))])
    .card();
