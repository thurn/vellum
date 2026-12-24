// Generated from the card store by `just card header`: notes go below the end marker.
//! Palliation Accord {3}{W}{U}
//! Enchantment
//!
//! Whenever a creature an opponent controls becomes tapped, put a palliation counter on this
//! enchantment.
//! Remove a palliation counter from this enchantment: Prevent the next 1 damage that would be dealt
//! to you this turn.
// End of the generated card header.
// Provisional (unread b704ae66b43f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::PalliationAccord
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&add_counters(this(), CounterKind::Palliation, 1)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Palliation)]))
            .effect(&prevent_next_damage(Recipients::Players(you()), 1)),
    ])
    .card();
