// Generated from the card store by `just card header`: notes go below the end marker.
//! Glider Staff {2}{W}
//! Artifact — Equipment
//!
//! When this Equipment enters, airbend up to one target creature. (Exile it. While it's exiled, its
//! owner may cast it for {2} rather than its mana cost.)
//! Equipped creature gets +1/+1 and has flying.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GliderStaff
    .abilities(&[
        when_enters(&airbend(target()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .card();
