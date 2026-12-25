// Generated from the card store by `just card header`: notes go below the end marker.
//! Taste for Mayhem {R}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +2/+0.
//! Hellbent — Enchanted creature gets an additional +2/+0 as long as you have no cards in hand.
// End of the generated card header.
// Provisional (unread 156356e5ce1b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TasteForMayhem
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            )),
            modifications: &[Modification::ModifyPt(2, 0)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Hellbent")])
    .card();
