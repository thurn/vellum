// Generated from the card store by `just card header`: notes go below the end marker.
//! Hot Springs {1}{G}
//! Enchantment — Aura
//!
//! Enchant land you control
//! Enchanted land has "{T}: Prevent the next 1 damage that would be dealt to any target this turn."
// End of the generated card header.
// Provisional (unread cd6e39038d27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::HotSprings
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::any_target())
        .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1))])
    .card();
