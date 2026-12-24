// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartouche of Knowledge {1}{U}
//! Enchantment — Aura Cartouche
//!
//! Enchant creature you control
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+1 and has flying.
// End of the generated card header.
// Provisional (unread 198de70f9570, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CartoucheOfKnowledge
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&draw(you(), 1)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
    ])
    .card();
