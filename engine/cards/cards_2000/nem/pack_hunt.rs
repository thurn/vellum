// Generated from the card store by `just card header`: notes go below the end marker.
//! Pack Hunt {3}{G}
//! Sorcery
//!
//! Search your library for up to three cards with the same name as target creature, reveal them,
//! put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (unread 96c7750d27c5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PackHunt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::Search {
            player: Players::You,
            filter: Filter::SameNameAs(&target()),
            count: Amount::Fixed(3),
            found: Found::RevealToHand,
        })])
    .card();
