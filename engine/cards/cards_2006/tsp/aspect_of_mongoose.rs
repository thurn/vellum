// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Mongoose {1}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has shroud. (It can't be the target of spells or abilities.)
//! When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
// End of the generated card header.
// Provisional (unread 49e3c9d5d089, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspectOfMongoose
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
        Ability::triggered(&Trigger::DIES).effect(&return_to_hand(that_card_from_your_graveyard())),
    ])
    .card();
