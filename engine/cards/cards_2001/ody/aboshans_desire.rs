// Generated from the card store by `just card header`: notes go below the end marker.
//! Aboshan's Desire {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has flying.
//! Threshold — Enchanted creature has shroud as long as there are seven or more cards in your
//! graveyard. (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread 7a9fce2c060c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AboshansDesire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::AddKeywords(Keywords::SHROUD)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();
