// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Molecule Suit {3}
//! Artifact — Equipment
//!
//! Equipped creature gets +2/+2 and has indestructible.
//! Equip commander {2}
//! Equip {4}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const COMMANDER: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Commander,
    ]),
)];

pub static CARD: CardDef = Printed::UnstableMoleculeSuit
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
            ],
        }),
        Ability::equip_quality(&COMMANDER, mana("{2}")),
        Ability::equip(mana("{4}")),
    ])
    .card();
