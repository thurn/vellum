// Generated from the card store by `just card header`: notes go below the end marker.
//! Super Strength {4}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +4/+4 and has trample and ward {1}. (Whenever enchanted creature becomes
//! the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
// End of the generated card header.
// Provisional (unread 13fdcc37b38a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuperStrength
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(4, 4),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();
