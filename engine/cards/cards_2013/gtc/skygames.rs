// Generated from the card store by `just card header`: notes go below the end marker.
//! Skygames {1}{U}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Target creature gains flying until end of turn. Activate only as a
//! sorcery."
// End of the generated card header.
// Provisional (unread 87e1d0bec470, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Skygames
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .as_a_sorcery()
        .target(&TargetSpec::creature())
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        ))])
    .card();
