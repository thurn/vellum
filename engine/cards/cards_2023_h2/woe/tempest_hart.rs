// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempest Hart {3}{G}
//! Creature — Elemental Elk, 3/4
//!
//! Trample
//! Whenever you cast a spell with mana value 5 or greater, put a +1/+1 counter on this creature.
//!
//! Scan the Clouds {1}{U}
//! Instant — Adventure
//!
//! Draw two cards, then discard two cards. (Then exile this card. You may cast the creature later
//! from exile.)
// End of the generated card header.
// Provisional (unread 8eb0b1506a51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TempestHart,
    PrintedShape::TempestHart,
    &[
        Printed::TempestHart
            .keywords(Keywords::TRAMPLE)
            .abilities(&[Ability::triggered(
                &const { Trigger::casts(Players::You, mana_value_at_least(5)) },
            )
            .effect(&add_counters(this(), CounterKind::PlusOne, 1))]),
        Printed::ScanTheClouds
            .abilities(&[Ability::spell().effect(&sequence(&[draw(you(), 2), discard(you(), 2)]))])
            .wordings(&[Wording::of(0).joined(&[Join::Then])]),
    ],
);
