// Generated from the card store by `just card header`: notes go below the end marker.
//! Divine Visitation {3}{W}{W}
//! Enchantment
//!
//! If one or more creature tokens would be created under your control, that many 4/4 white Angel
//! creature tokens with flying and vigilance are created instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Divine Visitation
static ANGEL: CardDef = Token::AngelToken
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .card();

pub static CARD: CardDef = Printed::DivineVisitation
    .abilities(&[Ability::replacing(&Replacement::creates_instead(
        Players::You,
        Types::CREATURE,
        &ANGEL,
    ))])
    .card()
    .creating(&[&ANGEL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
