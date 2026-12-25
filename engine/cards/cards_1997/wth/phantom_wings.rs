// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantom Wings {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Sacrifice this Aura: Return enchanted creature to its owner's hand.
// End of the generated card header.
// Provisional (unread c952427ca2c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhantomWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .effect(&return_to_hand(Objects::AttachedTo)),
    ])
    .card();
