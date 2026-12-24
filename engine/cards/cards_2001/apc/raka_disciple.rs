// Generated from the card store by `just card header`: notes go below the end marker.
//! Raka Disciple {R}
//! Creature — Minotaur Wizard, 1/1
//!
//! {W}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! {U}, {T}: Target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread a2b67c6b0c37, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::RakaDisciple
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
