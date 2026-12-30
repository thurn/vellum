// Generated from the card store by `just card header`: notes go below the end marker.
//! Saddle of the Cavalier {2}{G}
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3 and can't be blocked by creatures with power 3 or less.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SaddleOfTheCavalier
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 3)],
        }),
        Ability::rule_change(&blocked_by(
            Objects::AttachedTo,
            BlockedBy::Matching(&power_at_most(3)),
        )),
        Ability::equip(mana("{3}")),
    ])
    .card();
