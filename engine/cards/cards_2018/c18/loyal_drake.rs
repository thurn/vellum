// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Drake {2}{U}
//! Creature — Drake, 2/2
//!
//! Flying
//! Lieutenant — At the beginning of combat on your turn, if you control your commander, draw a
//! card.
// End of the generated card header.
// Provisional (unread 1fed4f9696a5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalDrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Commander,
                        Filter::Owned(&Players::You),
                        Filter::Whose(&Players::You),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .lieutenant()
            .effect(&draw(you(), 1)),
    ])
    .card();
