// Generated from the card store by `just card header`: notes go below the end marker.
//! The Reaver Cleaver {2}{R}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +1/+1 and has trample and "Whenever this creature deals combat damage to
//! a player or planeswalker, create that many Treasure tokens."
//! Equip {3}
// End of the generated card header.
// Provisional (unread daeb10b5fb8b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::TheReaverCleaver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{3}")),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER).effect(
            &create_tokens_arriving(you(), &TREASURE, Amount::Carried, Arrival::NONE),
        ),
    ])
    .card()
    .creating(&[&TREASURE]);
