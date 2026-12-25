// Generated from the card store by `just card header`: notes go below the end marker.
//! Medic's Kitesail {2}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+0 and has flying and "Whenever this creature attacks, you gain 1
//! life."
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (unread 55ea2be4bae1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MedicsKitesail
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[whenever_attacks(&gain_life(you(), 1))])
    .card();
