// Generated from the card store by `just card header`: notes go below the end marker.
//! Mowu, Loyal Companion {3}{G}
//! Legendary Creature — Dog, 3/3
//!
//! Vigilance, trample
//! If one or more +1/+1 counters would be put on Mowu, that many plus one +1/+1 counters are put on
//! it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MowuLoyalCompanion
    .keywords(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &Filter::OneOf(&Objects::This),
        Some(CounterKind::PlusOne),
        false,
        Rewrite::Plus(1),
    ))])
    .card();
