// Generated from the card store by `just card header`: notes go below the end marker.
//! Drover Grizzly {2}{G}
//! Creature — Bear Mount, 4/2
//!
//! Whenever this creature attacks while saddled, creatures you control gain trample until end of
//! turn.
//! Saddle 1 (Tap any number of other creatures you control with total power 1 or more: This Mount
//! becomes saddled until end of turn. Saddle only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DroverGrizzly
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .triggers_while(&Condition::Is(Objects::This, Filter::Saddled))
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            )),
        Ability::saddle(1),
    ])
    .card();
