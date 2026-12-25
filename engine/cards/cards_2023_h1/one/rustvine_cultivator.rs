// Generated from the card store by `just card header`: notes go below the end marker.
//! Rustvine Cultivator {G}
//! Creature — Phyrexian Elf Druid, 1/2
//!
//! {T}: Put an oil counter on this creature.
//! {T}, Remove an oil counter from this creature: Untap target land.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustvineCultivator
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Oil, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::remove(CounterKind::Oil),
        ]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&Effect::Untap(target())),
    ])
    .card();
