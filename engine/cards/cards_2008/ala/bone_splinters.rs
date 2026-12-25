// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone Splinters {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature.
//! Destroy target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::BoneSplinters
    .additional_cost(&[CostPart::sacrifice(creature())])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])
    .card();
