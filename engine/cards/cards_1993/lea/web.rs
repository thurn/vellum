// Generated from the card store by `just card header`: notes go below the end marker.
//! Web {G}
//! Enchantment — Aura
//!
//! Enchant creature (Target a creature as you cast this. This card enters attached to that
//! creature.)
//! Enchanted creature gets +0/+2 and has reach. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (unread cbe8ae9e906d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Web
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(0, 2),
                Modification::AddKeywords(Keywords::REACH),
            ],
        }),
    ])
    .card();
