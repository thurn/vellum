// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaldra Compleat {7}
//! Legendary Artifact — Equipment
//!
//! Living weapon
//! Indestructible
//! Equipped creature gets +5/+5 and has first strike, trample, indestructible, haste, and "Whenever
//! this creature deals combat damage to a creature, exile that creature."
//! Equip {7}
// End of the generated card header.
// Provisional (unread 27c6e467e261, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{PHYREXIAN_GERM, living_weapon};

pub static CARD: CardDef = Printed::KaldraCompleat
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        living_weapon(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(5, 5),
                Modification::AddKeywords(Keywords::FIRST_STRIKE),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{7}")),
    ])
    .wordings(&[Wording::of(1).refers(&[(2, Reference::That(ReferenceNoun::Creature))])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&exile(that_card())),
    ])
    .card()
    .creating(&[&PHYREXIAN_GERM]);
