// Generated from the card store by `just card header`: notes go below the end marker.
//! Unflinching Hortimancer {1}{W}
//! Creature — Human Cleric, 2/1
//!
//! Ward {1} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {1}.)
//! Whenever you gain life, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 401d3ca18183, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnflinchingHortimancer
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card();
