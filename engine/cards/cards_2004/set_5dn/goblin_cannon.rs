// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Cannon {4}
//! Artifact
//!
//! {2}: This artifact deals 1 damage to any target. Sacrifice this artifact.
// End of the generated card header.
// Provisional (unread 0087c94913c1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinCannon
    .abilities(&[Ability::activated(Cost::mana(mana("{2}")))
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(1),
            sacrifice(this()),
        ]))])
    .card();
