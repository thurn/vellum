// Generated from the card store by `just card header`: notes go below the end marker.
//! Wandering Champion {1}{W}
//! Creature — Human Monk, 3/1
//!
//! Whenever this creature deals combat damage to a player, if you control a blue or red permanent,
//! you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 7e2311713dd0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WanderingChampion
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::AnyOf(&[Filter::Colors(Colors::BLUE), Filter::Colors(Colors::RED)]),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &draw(you(), 1)),
            ])),
    ])
    .card();
