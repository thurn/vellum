// Generated from the card store by `just card header`: notes go below the end marker.
//! Fade from Memory {B}
//! Instant
//!
//! Exile target card from a graveyard.
//! Cycling {B} ({B}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 15209201061c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FadeFromMemory
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&exile(target())),
        Ability::cycling(mana("{B}")),
    ])
    .card();
