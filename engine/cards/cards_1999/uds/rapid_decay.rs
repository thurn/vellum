// Generated from the card store by `just card header`: notes go below the end marker.
//! Rapid Decay {1}{B}
//! Instant
//!
//! Exile up to three target cards from a single graveyard.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 094a5921d464, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RapidDecay
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(3, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
