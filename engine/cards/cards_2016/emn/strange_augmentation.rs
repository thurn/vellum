// Generated from the card store by `just card header`: notes go below the end marker.
//! Strange Augmentation {B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1.
//! Delirium — Enchanted creature gets an additional +2/+2 as long as there are four or more card
//! types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread 9d6f29ccea02, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrangeAugmentation
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(2, "Delirium")])
    .card();
