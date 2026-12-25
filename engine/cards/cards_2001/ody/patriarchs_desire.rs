// Generated from the card store by `just card header`: notes go below the end marker.
//! Patriarch's Desire {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/-2.
//! Threshold — Enchanted creature gets an additional +2/-2 as long as there are seven or more cards
//! in your graveyard.
// End of the generated card header.
// Provisional (unread c507de3cafaa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PatriarchsDesire
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, -2)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::ModifyPt(2, -2)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Threshold")])
    .card();
