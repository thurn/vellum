// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulkbuster Armor {4}
//! Legendary Artifact — Equipment
//!
//! Equipped creature has base power and toughness 9/9 and has flying.
//! Equip Hero {3}
//! Equip {6}
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const HERO_YOU_CONTROL: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Subtype(Subtype::Hero),
    ]),
)];

pub static CARD: CardDef = Printed::HulkbusterArmor
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::SetBasePt(&Amount::Fixed(9), &Amount::Fixed(9)),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::equip_quality(&HERO_YOU_CONTROL, mana("{3}")),
        Ability::equip(mana("{6}")),
    ])
    .card();
