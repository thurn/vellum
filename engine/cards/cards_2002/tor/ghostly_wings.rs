// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Wings {1}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +1/+1 and has flying.
//! Discard a card: Return enchanted creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 6fdfa368679e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyWings
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)]))
            .effect(&return_to_hand(Objects::AttachedTo)),
    ])
    .card();
