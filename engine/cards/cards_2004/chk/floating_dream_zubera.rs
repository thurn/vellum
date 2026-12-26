// Generated from the card store by `just card header`: notes go below the end marker.
//! Floating-Dream Zubera {1}{U}
//! Creature — Zubera Spirit, 1/2
//!
//! When this creature dies, draw a card for each Zubera that died this turn.
// End of the generated card header.
// Provisional (unread 0f6ae0373918, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FloatingDreamZubera
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&Effect::Draw {
        player: you(),
        count: Amount::Tally(
            Players::EachPlayer,
            Tally::ZoneMoves(ZoneMoves::died(&Filter::Subtype(Subtype::Zubera))),
            Span::ThisTurn,
        ),
    })])
    .card();
