// Generated from the card store by `just card header`: notes go below the end marker.
//! Eligeth, Crossroads Augur {4}{U}{U}
//! Legendary Creature — Sphinx, 5/6
//!
//! Flying
//! If you would scry a number of cards, draw that many cards instead.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EligethCrossroadsAugur
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::draws_instead_of_scrying(Players::You)),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
