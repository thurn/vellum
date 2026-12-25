// Generated from the card store by `just card header`: notes go below the end marker.
//! Slavering Nulls {1}{R}
//! Creature — Goblin Zombie, 2/1
//!
//! Whenever this creature deals combat damage to a player, if you control a Swamp, you may have
//! that player discard a card.
// End of the generated card header.
// Provisional (unread 878197e3bdcd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlaveringNulls
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Swamp),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &discard(that_player(), 1))),
    ])
    .card();
