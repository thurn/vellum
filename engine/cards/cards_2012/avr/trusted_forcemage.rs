// Generated from the card store by `just card header`: notes go below the end marker.
//! Trusted Forcemage {2}{G}
//! Creature — Human Shaman, 2/2
//!
//! Soulbond (You may pair this creature with another unpaired creature when either enters. They
//! remain paired for as long as you control both of them.)
//! As long as this creature is paired with another creature, each of those creatures gets +1/+1.
// End of the generated card header.
// Provisional (unread ea944921258c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrustedForcemage
    .abilities(&[
        Ability::soulbond(),
        Ability::soulbond_other(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Pair,
            condition: Some(Condition::Paired(Objects::This)),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
