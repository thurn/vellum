// Generated from the card store by `just card header`: notes go below the end marker.
//! Necra Disciple {B}
//! Creature — Human Wizard, 1/1
//!
//! {G}, {T}: Add one mana of any color.
//! {W}, {T}: Prevent the next 1 damage that would be dealt to any target this turn.
// End of the generated card header.
// Phase draft 845c1c9e2370: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::NecraDisciple
    .abilities(&[
        Ability::mana(
            Cost::of(mana("{G}"), &[CostPart::TAP]),
            ManaSet::any_color(1),
        ),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
    ])
    .card();
