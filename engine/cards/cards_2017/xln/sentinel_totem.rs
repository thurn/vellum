// Generated from the card store by `just card header`: notes go below the end marker.
//! Sentinel Totem {1}
//! Artifact
//!
//! When this artifact enters, scry 1. (Look at the top card of your library. You may put that card
//! on the bottom.)
//! {T}, Exile this artifact: Exile all graveyards.
// End of the generated card header.
// Provisional (unread e410cf409436, rulings, ui): `just set debt` says what is left to settle.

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
