// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl's Desire {1}{R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has first strike.
//! Threshold — Enchanted creature gets +3/+0 as long as there are seven or more cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread b8409188947d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamahlsDesire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();
