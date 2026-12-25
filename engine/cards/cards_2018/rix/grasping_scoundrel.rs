// Generated from the card store by `just card header`: notes go below the end marker.
//! Grasping Scoundrel {B}
//! Creature — Human Pirate, 1/1
//!
//! This creature gets +1/+0 as long as it's attacking.
// End of the generated card header.
// Provisional (unread 73cf0df4aaa6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GraspingScoundrel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Is(this(), Filter::Attacking)),
        modifications: &[Modification::ModifyPt(1, 0)],
    })])
    .card();
