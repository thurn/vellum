// Generated from the card store by `just card header`: notes go below the end marker.
//! Sleeper's Guile {2}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black
//! creatures.)
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 3dba9f059f7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SleepersGuile
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FEAR)],
        }),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .card();
