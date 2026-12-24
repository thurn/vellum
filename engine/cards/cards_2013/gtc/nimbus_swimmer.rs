// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimbus Swimmer {X}{G}{U}
//! Creature — Leviathan, 0/0
//!
//! Flying
//! This creature enters with X +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread c551345f743d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbusSwimmer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::X,
    ))])
    .card();
