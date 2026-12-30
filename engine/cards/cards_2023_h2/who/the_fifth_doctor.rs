// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fifth Doctor {2}{W}{U}
//! Legendary Creature — Time Lord Doctor, 2/2
//!
//! Peaceful Coexistence — At the beginning of your end step, put a +1/+1 counter on each creature
//! you control that didn't attack or enter this turn. Untap those creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature you control that didn't attack or enter this turn".
const RESTED: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::You),
    Filter::Not(&Filter::AttackedThisTurn),
    Filter::Not(&Filter::EnteredThisTurn),
]);

pub static CARD: CardDef = Printed::TheFifthDoctor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            add_counters(permanents(RESTED), CounterKind::PlusOne, 1),
            Effect::Untap(permanents(RESTED)),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(0, "Peaceful Coexistence")])
    .card();
