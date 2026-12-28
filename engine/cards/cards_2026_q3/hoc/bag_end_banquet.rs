// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag End Banquet {6}
//! Artifact
//!
//! When this artifact enters, create three Food tokens.
//! {T}: Add {C} for each Food you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::BagEndBanquet
    .abilities(&[
        when_enters(&create_tokens(you(), &FOOD, 3)),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Food),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        ),
    ])
    .card()
    .creating(&[&FOOD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
