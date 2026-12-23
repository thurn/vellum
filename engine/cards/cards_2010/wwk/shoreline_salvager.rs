// Generated from the card store by `just card header`: notes go below the end marker.
//! Shoreline Salvager {3}{B}
//! Creature — Surrakar, 3/3
//!
//! Whenever this creature deals combat damage to a player, if you control an Island, you may draw a
//! card.
// End of the generated card header.
// Phase draft 22a379a4b57b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShorelineSalvager
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Island),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &draw(you(), 1))),
    ])
    .card();
