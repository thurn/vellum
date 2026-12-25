// Generated from the card store by `just card header`: notes go below the end marker.
//! Caustic Tar {4}{B}{B}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Target player loses 3 life."
// End of the generated card header.
// Provisional (unread 8c13e17ab877, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CausticTar
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::player())
        .effect(&lose_life(target_player(), 3))])
    .card();
