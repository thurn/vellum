// Generated from the card store by `just card header`: notes go below the end marker.
//! Fade from Memory {B}
//! Instant
//!
//! Exile target card from a graveyard.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Phase draft 15209201061c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FadeFromMemory
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::cycling(mana("{B}")),
    ])
    .card();
