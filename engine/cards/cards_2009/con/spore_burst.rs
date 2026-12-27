// Generated from the card store by `just card header`: notes go below the end marker.
//! Spore Burst {3}{G}
//! Sorcery
//!
//! Domain — Create a 1/1 green Saproling creature token for each basic land type among lands you
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spore Burst
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SporeBurst
    .abilities(&[Ability::spell().effect(&create_tokens_arriving(
        you(),
        &SAPROLING,
        Amount::Distinct(
            Quality::BasicLandType,
            &permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ])),
        ),
        Arrival::NONE,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Domain")])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
