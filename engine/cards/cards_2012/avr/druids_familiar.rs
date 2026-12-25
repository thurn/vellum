// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid's Familiar {3}{G}
//! Creature — Bear, 2/2
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as this creature is paired with another creature, each of those creatures gets +2/+2.
// End of the generated card header.
// Provisional (unread f9dda82de78a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DruidsFamiliar
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
