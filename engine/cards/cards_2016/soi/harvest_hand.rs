// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvest Hand {3}
//! Artifact Creature — Scarecrow, 2/2
//!
//! When this creature dies, return it to the battlefield transformed under your control.
//!
//! Scrounged Scythe
//! Artifact — Equipment
//!
//! Equipped creature gets +1/+1.
//! As long as equipped creature is a Human, it has menace. (It can't be blocked except by two or
//! more creatures.)
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HarvestHand,
    PrintedShape::HarvestHand,
    &[
        Printed::HarvestHand.abilities(&[Ability::triggered(&Trigger::DIES)
            .effect(&return_transformed_under(this_card_in_graveyard(), you()))]),
        Printed::ScroungedScythe.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: Objects::AttachedTo,
                condition: Some(Condition::Is(
                    Objects::AttachedTo,
                    Filter::Subtype(Subtype::Human),
                )),
                modifications: &[Modification::AddKeywords(Keywords::MENACE)],
            }),
            Ability::equip(mana("{2}")),
        ]),
    ],
);
