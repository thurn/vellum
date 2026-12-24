// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypochondria {1}{W}
//! Enchantment
//!
//! {W}, Discard a card: Prevent the next 3 damage that would be dealt to any target this turn.
//! {W}, Sacrifice this enchantment: Prevent the next 3 damage that would be dealt to any target
//! this turn.
// End of the generated card header.
// Provisional (unread 3402f70b9972, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Hypochondria
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 3)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 3)),
    ])
    .card();
