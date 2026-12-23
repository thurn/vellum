// Generated from the card store by `just card header`: notes go below the end marker.
//! Cartouche of Knowledge {1}{U}
//! Enchantment — Aura Cartouche
//!
//! Enchant creature you control
//! When this Aura enters, draw a card.
//! Enchanted creature gets +1/+1 and has flying.
// End of the generated card header.
// Phase draft 198de70f9570: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
