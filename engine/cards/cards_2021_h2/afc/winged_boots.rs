// Generated from the card store by `just card header`: notes go below the end marker.
//! Winged Boots {1}{U}
//! Artifact — Equipment
//!
//! Equipped creature has flying and ward {4}. (Whenever equipped creature becomes the target of a
//! spell or ability an opponent controls, counter it unless that player pays {4}.)
//! Equip {1}
// End of the generated card header.
// Provisional (unread c2db2438e546, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WingedBoots
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{1}")),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{4}")))])
    .card();
