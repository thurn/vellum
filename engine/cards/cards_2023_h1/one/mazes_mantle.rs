// Generated from the card store by `just card header`: notes go below the end marker.
//! Maze's Mantle {2}{G}
//! Enchantment — Aura
//!
//! Flash
//! Enchant creature
//! When this Aura enters, if enchanted creature has toxic, that creature gains hexproof until end
//! of turn.
//! Enchanted creature gets +2/+2.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MazesMantle
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        when_enters(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ))
        .only_if(&Condition::Is(Objects::AttachedTo, Filter::WithToxic)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .card();
