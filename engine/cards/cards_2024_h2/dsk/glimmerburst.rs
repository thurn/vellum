// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmerburst {3}{U}
//! Instant
//!
//! Draw two cards. Create a 1/1 white Glimmer enchantment creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Glimmerburst
static GLIMMER: CardDef = Token::GlimmerToken.card();

pub static CARD: CardDef = Printed::Glimmerburst
    .abilities(&[Ability::spell().effect(&sequence(&[
        draw(you(), 2),
        create_tokens(you(), &GLIMMER, 1),
    ]))])
    .card()
    .creating(&[&GLIMMER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
