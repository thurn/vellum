// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel Totem {1}
//! Artifact
//!
//! When this artifact enters, scry 1. (Look at the top card of your library. You may put that card
//! on the bottom.)
//! {T}, Exile this artifact: Exile all graveyards.
// End of the generated card header.
// Phase draft e410cf409436: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SentinelTotem
    .abilities(&[
        when_enters(&scry(you(), 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::This(CostAction::Exile),
        ]))
        .effect(&exile(Objects::All {
            zone: Zone::Graveyard,
            filter: Filter::Any,
        })),
    ])
    .card();
