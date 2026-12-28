// Generated from the card store by `just card header`: notes go below the end marker.
//! Shred Memory {1}{B}
//! Instant
//!
//! Exile up to four target cards from a single graveyard.
//! Transmute {1}{B}{B} ({1}{B}{B}, Discard this card: Search your library for a card with the same
//! mana value as this card, reveal it, put it into your hand, then shuffle. Transmute only as a
//! sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShredMemory
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(4, TargetKind::GraveyardCard, Filter::Any).same_owner())
            .effect(&exile(target())),
        Ability::transmute(mana("{1}{B}{B}")),
    ])
    .card();
