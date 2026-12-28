// Generated from the card store by `just card header`: notes go below the end marker.
//! Groundchuck & Dirtbag {4}{G}{G}
//! Legendary Creature — Ox Mole Mutant, 8/8
//!
//! Trample
//! Whenever you tap a land for mana, add {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::GroundchuckDirtbag
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::mana_change(&ManaChange::adds(
        Tapped::Your(Filter::Types(Types::LAND)),
        Added::Of(ManaSet::one(ManaColor::Green)),
    ))])
    .card();
