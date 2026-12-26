// Generated from the card store by `just card header`: notes go below the end marker.
//! Leather Armor {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +0/+1 and has ward {1}. (Whenever equipped creature becomes the target of
//! a spell or ability an opponent controls, counter it unless that player pays {1}.)
//! Equip {0}. Activate only once each turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LeatherArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 1), Modification::grant(0)],
        }),
        Ability::equip(mana("{0}")).once_each_turn(),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
