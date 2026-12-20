// Generated from the card store by `just card header`: notes go below the end marker.
//! Ali Baba {R}
//! Creature — Human Rogue, 1/1
//!
//! {R}: Tap target Wall.
// End of the generated card header.
// Phase draft 41501ea552e6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AliBaba
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Subtype(Subtype::Wall),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
