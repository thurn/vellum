// Generated from the card store by `just card header`: notes go below the end marker.
//! Aspect of Lamprey {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature you control
//! When this Aura enters, target opponent discards two cards.
//! Enchanted creature has lifelink.
// End of the generated card header.
// Phase draft 916ef6f53e89: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AspectOfLamprey
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 2)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
    ])
    .card();
