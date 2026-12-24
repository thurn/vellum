// Generated from the card store by `just card header`: notes go below the end marker.
//! Racecourse Fury {R}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Target creature gains haste until end of turn."
// End of the generated card header.
// Provisional (unread 3736403415d7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RacecourseFury
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::HASTE)],
            Duration::EndOfTurn,
        ))])
    .card();
