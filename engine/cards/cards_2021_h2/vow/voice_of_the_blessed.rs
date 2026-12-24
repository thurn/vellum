// Generated from the card store by `just card header`: notes go below the end marker.
//! Voice of the Blessed {W}{W}
//! Creature — Spirit Cleric, 2/2
//!
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! As long as this creature has four or more +1/+1 counters on it, it has flying and vigilance.
//! As long as this creature has ten or more +1/+1 counters on it, it has indestructible.
// End of the generated card header.
// Provisional (unread 212ecbd57e91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoiceOfTheBlessed
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::AddKeywords(
                Keywords::FLYING.union(Keywords::VIGILANCE),
            )],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(10),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
    ])
    .card();
