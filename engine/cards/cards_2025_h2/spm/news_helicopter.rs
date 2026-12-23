// Generated from the card store by `just card header`: notes go below the end marker.
//! News Helicopter {3}
//! Artifact Creature — Construct, 1/1
//!
//! Flying
//! When this creature enters, create a 1/1 green and white Human Citizen creature token.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: News Helicopter
static HUMAN_CITIZEN: CardDef = Token::HumanCitizenToken.card();

pub static CARD: CardDef = Printed::NewsHelicopter
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&create_tokens(you(), &HUMAN_CITIZEN, 1))])
    .card()
    .creating(&[&HUMAN_CITIZEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
