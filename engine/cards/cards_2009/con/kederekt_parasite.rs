// Generated from the card store by `just card header`: notes go below the end marker.
//! Kederekt Parasite {B}
//! Creature — Horror, 1/1
//!
//! Whenever an opponent draws a card, if you control a red permanent, you may have this creature
//! deal 1 damage to that player.
// End of the generated card header.
// Provisional (unread abd1fffe3d6e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KederektParasite
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::EachOpponent) })
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        Filter::Colors(Colors::RED),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&may(you(), &deal_damage_to(that_player(), 1))),
    ])
    .card();
