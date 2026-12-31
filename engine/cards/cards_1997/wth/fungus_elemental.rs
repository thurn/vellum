// Generated from the card store by `just card header`: notes go below the end marker.
//! Fungus Elemental {3}{G}
//! Creature — Fungus Elemental, 3/3
//!
//! {G}, Sacrifice a Forest: Put a +2/+2 counter on this creature. Activate only if this creature
//! entered this turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FungusElemental
    .abilities(&[Ability::activated(Cost::of(
        mana("{G}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Forest))],
    ))
    .effect(&add_counters(this(), CounterKind::PlusTwoPlusTwo, 1))
    .only_if(&Condition::EnteredThisTurn(Objects::This))])
    .card();
