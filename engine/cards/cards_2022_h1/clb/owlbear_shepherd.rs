// Generated from the card store by `just card header`: notes go below the end marker.
//! Owlbear Shepherd {2}{G}
//! Creature — Goblin Druid, 1/4
//!
//! At the beginning of your end step, if creatures you control have total power 8 or greater, draw
//! a card.
// End of the generated card header.
// Provisional (unread f5e79505a964, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OwlbearShepherd
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Power(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(8),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
