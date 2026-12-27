// Generated from the card store by `just card header`: notes go below the end marker.
//! Vesuva
//! Land
//!
//! You may have this land enter tapped as a copy of any land on the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Rewrite;

pub static CARD: CardDef = Printed::Vesuva
    .abilities(&[Ability::replacing(&Replacement::this_enters(
        Rewrite::EnterAsCopy {
            of: &Filter::Types(Types::LAND),
            zone: Zone::Battlefield,
            tapped: true,
            except: None,
            when_you_do: None,
            duration: Duration::Indefinite,
            type_counters: &[],
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
