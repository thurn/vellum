// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Scarring {1}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and has "When this creature dies, draw a card."
// End of the generated card header.
// Provisional (unread 4583d1bd22b0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalScarring
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0), Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();
