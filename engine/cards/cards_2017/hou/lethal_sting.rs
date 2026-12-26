// Generated from the card store by `just card header`: notes go below the end marker.
//! Lethal Sting {2}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, put a -1/-1 counter on a creature you control.
//! Destroy target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LethalSting
    .additional_cost(&[CostPart::blight(1)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
