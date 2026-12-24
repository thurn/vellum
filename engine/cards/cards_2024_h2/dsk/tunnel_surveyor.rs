// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel Surveyor {2}{U}
//! Creature — Human Detective, 2/2
//!
//! When this creature enters, create a 1/1 white Glimmer enchantment creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tunnel Surveyor
static GLIMMER: CardDef = Token::GlimmerToken.card();

pub static CARD: CardDef = Printed::TunnelSurveyor
    .abilities(&[when_enters(&create_tokens(you(), &GLIMMER, 1))])
    .card()
    .creating(&[&GLIMMER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
