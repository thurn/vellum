// Generated from the card store by `just card header`: notes go below the end marker.
//! Thief's Knife {2}{U}
//! Artifact — Equipment
//!
//! Job select (When this Equipment enters, create a 1/1 colorless Hero creature token, then attach
//! this to it.)
//! Equipped creature gets +1/+1, has "Whenever this creature deals combat damage to a player, draw
//! a card," and is a Rogue in addition to its other types.
//! Equip {4}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::ThiefsKnife
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::grant(0),
                Modification::AddSubtype(Subtype::Rogue),
            ],
        }),
        Ability::equip(mana("{4}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&draw(you(), 1)),
    ])
    .card()
    .creating(&[&HERO]);
