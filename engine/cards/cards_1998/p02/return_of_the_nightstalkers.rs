// Generated from the card store by `just card header`: notes go below the end marker.
//! Return of the Nightstalkers {5}{B}{B}
//! Sorcery
//!
//! Return all Nightstalker permanent cards from your graveyard to the battlefield. Then destroy all
//! Swamps you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReturnOfTheNightstalkers
    .abilities(&[Ability::spell().effect(&sequence(&[
        return_to_battlefield(cards_in(
            Zone::Graveyard,
            &you(),
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Subtype(Subtype::Nightstalker),
            ]),
        )),
        destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Swamp),
            Filter::Whose(&Players::You),
        ]))),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
