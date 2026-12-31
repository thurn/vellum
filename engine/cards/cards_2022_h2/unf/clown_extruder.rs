// Generated from the card store by `just card header`: notes go below the end marker.
//! Clown Extruder
//! Artifact — Attraction
//!
//! Visit — Create a 1/1 white Clown Robot artifact creature token.
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CLOWN_ROBOT: CardDef = Token::ClownRobotToken.card();

pub static CARD: CardDef = Printed::ClownExtruder
    .abilities(&[visit(&create_tokens(you(), &CLOWN_ROBOT, 1))])
    .card()
    .creating(&[&CLOWN_ROBOT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXTRUDER: &str = Card::ClownExtruder;
    const ROBOT: &str = "Clown Robot Token";

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Clown Extruder makes a Clown Robot")
        .battlefield(P0, &[EXTRUDER])
        .visits(P0, 6)
        .actions(&[Resolve, ME.controls(ROBOT, 1), ME.token_pt(ROBOT, 1, 1)])];
}
