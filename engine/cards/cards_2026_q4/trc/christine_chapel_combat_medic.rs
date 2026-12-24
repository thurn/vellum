// Generated from the card store by `just card header`: notes go below the end marker.
//! Christine Chapel, Combat Medic {3}{G}
//! Legendary Creature — Human Doctor, 2/2
//!
//! Strange new worlds — When Christine Chapel enters, you gain life equal to the number of
//! differently named lands you control.
//! Whenever you gain life, put two +1/+1 counters on Christine Chapel.
// End of the generated card header.
// Provisional (unread 7142b9e0e388, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChristineChapelCombatMedic
    .abilities(&[
        when_enters(&Effect::GainLife {
            player: you(),
            amount: Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            2,
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();
