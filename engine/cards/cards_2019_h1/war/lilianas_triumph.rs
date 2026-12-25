// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana's Triumph {1}{B}
//! Instant
//!
//! Each opponent sacrifices a creature of their choice. If you control a Liliana planeswalker, each
//! opponent also discards a card.
// End of the generated card header.
// Provisional (unread d6d905ab3885, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LilianasTriumph
    .abilities(&[Ability::spell().effect(&sequence(&[
        sacrifice_chosen(each_opponent(), Filter::Types(Types::CREATURE), 1),
        if_then(
            Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Liliana),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &discard(each_opponent(), 1),
        ),
    ]))])
    .card();
