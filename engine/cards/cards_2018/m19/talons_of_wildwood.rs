// Generated from the card store by `just card header`: notes go below the end marker.
//! Talons of Wildwood {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has trample. (It can deal excess combat damage to the player
//! or planeswalker it's attacking.)
//! {2}{G}: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 543e7666a59f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TalonsOfWildwood
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}{G}")))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();
