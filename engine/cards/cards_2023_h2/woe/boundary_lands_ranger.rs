// Generated from the card store by `just card header`: notes go below the end marker.
//! Boundary Lands Ranger {1}{R}
//! Creature — Human Ranger, 2/2
//!
//! At the beginning of combat on your turn, if you control a creature with power 4 or greater, you
//! may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (unread 14c6eab6da0d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoundaryLandsRanger
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        power_at_least(4),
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
