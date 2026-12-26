// Generated from the card store by `just card header`: notes go below the end marker.
//! Neglected Heirloom {1}
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! When equipped creature transforms, transform this Equipment.
//! Equip {1}
//!
//! Ashmouth Blade
//! Artifact — Equipment
//!
//! Equipped creature gets +3/+3 and has first strike.
//! Equip {3}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::NeglectedHeirloom,
    PrintedShape::NeglectedHeirloom,
    &[
        Printed::NeglectedHeirloom.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::triggered(&Trigger::transforms(vellum_card::Subject::AttachedTo))
                .effect(&transform(this())),
            Ability::equip(mana("{1}")),
        ]),
        Printed::AshmouthBlade.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::FIRST_STRIKE),
                ],
            }),
            Ability::equip(mana("{3}")),
        ]),
    ],
);
