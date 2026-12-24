// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Gorgon {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+3 and has deathtouch. (Any amount of damage it deals to a creature
//! is enough to destroy it.)
// End of the generated card header.
// Provisional (unread 1abcb1b5475b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspectOfGorgon
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 3),
                Modification::AddKeywords(Keywords::DEATHTOUCH),
            ],
        }),
    ])
    .card();
