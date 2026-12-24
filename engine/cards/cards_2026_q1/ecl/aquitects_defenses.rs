// Generated from the card store by `just card header`: notes go below the end marker.
//! Aquitect's Defenses {1}{U}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature you control
//! When this Aura enters, enchanted creature gains hexproof until end of turn. (It can't be the
//! target of spells or abilities your opponents control.)
//! Enchanted creature gets +1/+2.
// End of the generated card header.
// Phase draft 1720f546d165: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AquitectsDefenses
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 2)],
        }),
    ])
    .card();
