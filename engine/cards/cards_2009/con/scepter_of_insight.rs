// Generated from the card store by `just card header`: notes go below the end marker.
//! Scepter of Insight {1}{U}{U}
//! Artifact
//!
//! {3}{U}, {T}: Draw a card.
// End of the generated card header.
// Phase draft 67bd3c16372e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScepterOfInsight
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{U}"), &[CostPart::TAP])).effect(&draw(you(), 1)),
    ])
    .card();
