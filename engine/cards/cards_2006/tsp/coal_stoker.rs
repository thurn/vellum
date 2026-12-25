// Generated from the card store by `just card header`: notes go below the end marker.
//! Coal Stoker {3}{R}
//! Creature — Elemental, 3/3
//!
//! When this creature enters, if you cast it from your hand, add {R}{R}{R}.
// End of the generated card header.
// Provisional (unread afaff0b648a3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CoalStoker
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(3)))])
    .card();
