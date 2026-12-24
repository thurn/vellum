// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiendish Panda {2}{W}{B}
//! Creature — Bear Demon, 3/2
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! When this creature dies, return another target non-Bear creature card with mana value less than
//! or equal to this creature's power from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiendishPanda
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Subtype(Subtype::Bear)),
                        Filter::Whose(&Players::You),
                        Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
                    ]),
                )
                .other(),
            )
            .effect(&return_to_battlefield(target())),
    ])
    .card();
