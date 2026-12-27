// Generated from the card store by `just card header`: notes go below the end marker.
//! Angelic Armaments {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2, has flying, and is a white Angel in addition to its other colors
//! and types.
//! Equip {4} ({4}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelicArmaments
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
                Modification::AddColors(Colors::WHITE),
                Modification::AddSubtype(Subtype::Angel),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
