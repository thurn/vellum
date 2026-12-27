// Generated from the card store by `just card header`: notes go below the end marker.
//! Gore Vassal {2}{W}
//! Creature — Phyrexian Dog, 2/1
//!
//! Sacrifice this creature: Put a -1/-1 counter on target creature. Then if that creature's
//! toughness is 1 or greater, regenerate it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::GoreVassal
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::MinusOne, 1),
            if_then(
                Condition::Is(Objects::Target(SpecIx::new(0)), toughness_at_least(1)),
                &regenerate(target()),
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen]).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
