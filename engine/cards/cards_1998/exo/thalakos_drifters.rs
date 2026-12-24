// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalakos Drifters {2}{U}{U}
//! Creature — Thalakos, 3/3
//!
//! Discard a card: This creature gains shadow until end of turn. (It can block or be blocked by
//! only creatures with shadow.)
// End of the generated card header.
// Provisional (unread 4eb643856946, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThalakosDrifters
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::SHADOW)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
