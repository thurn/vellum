// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightwalker {1}{W}
//! Creature — Human Warrior, 2/1
//!
//! This creature has flying as long as it has a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 92805aa5b8f3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lightwalker
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(
            Objects::This,
            with_counter(CounterKind::PlusOne),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
