// Generated from the card store by `just card header`: notes go below the end marker.
//! Stridehangar Automaton {3}
//! Artifact Creature — Construct, 1/4
//!
//! Thopters you control get +1/+1.
//! If one or more artifact tokens would be created under your control, those tokens plus an
//! additional 1/1 colorless Thopter artifact creature token with flying are created instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THOPTER: CardDef = Token::ThopterToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::StridehangarAutomaton
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Thopter),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::replacing(&Replacement::plus_token_to(
            Players::You,
            Types::ARTIFACT,
            &THOPTER,
        )),
    ])
    .card()
    .creating(&[&THOPTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
