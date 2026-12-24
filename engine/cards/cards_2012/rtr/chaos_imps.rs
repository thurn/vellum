// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Imps {4}{R}{R}
//! Creature — Imp, 6/5
//!
//! Flying
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
//! This creature has trample as long as it has a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread 8b2b1465b32f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChaosImps
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::UNLEASH[0],
        Ability::UNLEASH[1],
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Is(
                Objects::This,
                with_counter(CounterKind::PlusOne),
            )),
            modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
        }),
    ])
    .card();
