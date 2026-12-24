// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Cub {1}{W}
//! Creature — Cat Angel, 1/1
//!
//! Whenever this creature becomes the target of a spell or ability for the first time each turn,
//! put a +1/+1 counter on it.
//! As long as this creature has three or more +1/+1 counters on it, it has flying.
// End of the generated card header.
// Provisional (unread 26cd37a81a7d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicCub
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TARGET_OF_SPELL_OR_ABILITY)
            .first_time_each_turn()
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
    ])
    .card();
