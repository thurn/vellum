// Generated from the card store by `just card header`: notes go below the end marker.
//! Promising Duskmage {2}{B}
//! Creature — Human Warlock, 2/3
//!
//! When this creature dies, if it had a +1/+1 counter on it, draw a card.
// End of the generated card header.
// Provisional (unread 5952845aa44f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PromisingDuskmage
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .only_if(&Condition::Is(
            Objects::TriggeredOn,
            with_counter(CounterKind::PlusOne),
        ))
        .effect(&draw(you(), 1))])
    .card();
