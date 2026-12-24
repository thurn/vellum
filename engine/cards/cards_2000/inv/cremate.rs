// Generated from the card store by `just card header`: notes go below the end marker.
//! Cremate {B}
//! Instant
//!
//! Exile target card from a graveyard.
//! Draw a card.
// End of the generated card header.
// Phase draft b327105a2fe9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Cremate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
        .effect(&sequence(&[exile(target()), draw(you(), 1)]))])
    .card();
