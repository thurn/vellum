// Generated from the card store by `just card header`: notes go below the end marker.
//! Baloth Pup {1}{G}
//! Creature — Beast, 3/1
//!
//! This creature has trample as long as it has a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 1c47620776c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BalothPup
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .card();
