// Generated from the card store by `just card header`: notes go below the end marker.
//! Earth Rift {3}{R}
//! Sorcery
//!
//! Destroy target land.
//! Flashback {5}{R}{R} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Phase draft 0a89497147ba: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EarthRift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{R}{R}"),
        parts: &[],
    }])
    .card();
