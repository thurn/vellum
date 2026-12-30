// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghired, Conclave Exile {2}{R}{G}{W}
//! Legendary Creature — Human Shaman, 2/5
//!
//! When Ghired enters, create a 4/4 green Rhino creature token with trample.
//! Whenever Ghired attacks, populate. The token enters tapped and attacking. (To populate, create a
//! token that's a copy of a creature token you control.)
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ghired, Conclave Exile
static RHINO: CardDef = Token::RhinoToken.keywords(Keywords::TRAMPLE).card();

pub static CARD: CardDef = Printed::GhiredConclaveExile
    .abilities(&[
        when_enters(&create_tokens(you(), &RHINO, 1)),
        whenever_attacks(&populate_attacking()),
    ])
    .card()
    .creating(&[&RHINO]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
