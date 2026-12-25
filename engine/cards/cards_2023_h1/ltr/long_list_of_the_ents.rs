// Generated from the card store by `just card header`: notes go below the end marker.
//! Long List of the Ents {G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after VI.)
//! I, II, III, IV, V, VI — Note a creature type that hasn't been noted for this Saga. When you next
//! cast a creature spell of that type this turn, that creature enters with an additional +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LongListOfTheEnts
    .abilities(&[
        Ability::chapters::<1, 6>().effect(&sequence(&[note_unnoted_creature_type(), delay(1)])),
        Ability::triggered(
            &Trigger::casts(Players::You, creature())
                .next_this_turn()
                .of_the_chosen_type(),
        )
        .effect(&enters_with_additional(
            Objects::TriggeredOn,
            CounterKind::PlusOne,
            Amount::Fixed(1),
        )),
    ])
    .card();
