// Generated from the card store by `just card header`: notes go below the end marker.
//! Rancor {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0 and has trample.
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread f5b10f7eb20c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rancor
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 0),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .card();
