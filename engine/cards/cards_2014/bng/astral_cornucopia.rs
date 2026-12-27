// Generated from the card store by `just card header`: notes go below the end marker.
//! Astral Cornucopia {X}{X}{X}
//! Artifact
//!
//! This artifact enters with X charge counters on it.
//! {T}: Choose a color. Add one mana of that color for each charge counter on this artifact.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AstralCornucopia
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::X,
        )),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted_of_one_color(Amount::Counters(
                Objects::This,
                CounterKind::Charge,
            ))],
        ),
    ])
    .wordings(&[Wording::of(1).chooses_the_color()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
