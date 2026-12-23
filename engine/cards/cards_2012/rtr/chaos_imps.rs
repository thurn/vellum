// Generated from the card store by `just card header`: notes go below the end marker.
//! Chaos Imps {4}{R}{R}
//! Creature — Imp, 6/5
//!
//! Flying
//! Unleash (You may have this creature enter with a +1/+1 counter on it. It can't block as long as
//! it has a +1/+1 counter on it.)
//! This creature has trample as long as it has a +1/+1 counter on it.
// End of the generated card header.
// Phase draft 8b2b1465b32f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
