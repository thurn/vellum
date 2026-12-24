// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake of Vultures {3}{B}
//! Creature — Bird, 3/1
//!
//! Flying
//! {1}{B}, Sacrifice a creature: Regenerate this creature.
// End of the generated card header.
// Provisional (unread 75f19d377243, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeOfVultures
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
    ))
    .effect(&regenerate(this()))])
    .card();
