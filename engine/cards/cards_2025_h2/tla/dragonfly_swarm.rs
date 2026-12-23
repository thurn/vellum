// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonfly Swarm {1}{U}{R}
//! Creature — Dragon Insect, */3
//!
//! Flying, ward {1} (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays {1}.)
//! This creature's power is equal to the number of noncreature, nonland cards in your graveyard.
//! When this creature dies, if there's a Lesson card in your graveyard, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonflySwarm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::CREATURE)),
                    Filter::Not(&Filter::Types(Types::LAND)),
                ]),
            )))],
        }),
        Ability::triggered(&Trigger::DIES)
            .only_if(&Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Lesson),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
