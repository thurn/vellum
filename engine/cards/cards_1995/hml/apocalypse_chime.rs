// Generated from the card store by `just card header`: notes go below the end marker.
//! Apocalypse Chime {2}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Destroy all nontoken permanents with a name originally
//! printed in the Homelands expansion. They can't be regenerated.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApocalypseChime
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE])).effect(
            &destroy_without_regeneration(permanents(Filter::All(&[
                Filter::Not(&Filter::Token),
                Filter::NameFirstPrintedIn(FirstPrinted::Hml),
            ]))),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
