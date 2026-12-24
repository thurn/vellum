// Generated from the card store by `just card header`: notes go below the end marker.
//! Lagonna-Band Elder {2}{W}
//! Creature — Centaur Advisor, 3/2
//!
//! When this creature enters, if you control an enchantment, you gain 3 life.
// End of the generated card header.
// Provisional (unread 839d37d97951, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LagonnaBandElder
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&gain_life(you(), 3))])
    .card();
