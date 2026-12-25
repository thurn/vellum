// Generated from the card store by `just card header`: notes go below the end marker.
//! Mauhúr, Uruk-hai Captain {B}{R}
//! Legendary Creature — Orc Soldier, 2/2
//!
//! Menace
//! If one or more +1/+1 counters would be put on an Army, Goblin, or Orc you control, that many
//! plus one +1/+1 counters are put on it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MauhurUrukHaiCaptain
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::replacing(&Replacement::counters_put(
        &Filter::All(&[
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Army),
                Filter::Subtype(Subtype::Goblin),
                Filter::Subtype(Subtype::Orc),
            ]),
            Filter::Whose(&Players::You),
        ]),
        Some(CounterKind::PlusOne),
        false,
        Rewrite::Plus(1),
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
