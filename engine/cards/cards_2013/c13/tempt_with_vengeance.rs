// Generated from the card store by `just card header`: notes go below the end marker.
//! Tempt with Vengeance {X}{R}
//! Sorcery
//!
//! Tempting offer — Create X 1/1 red Elemental creature tokens with haste. Each opponent may create
//! X 1/1 red Elemental creature tokens with haste. For each opponent who does, create X 1/1 red
//! Elemental creature tokens with haste.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ELEMENTAL: CardDef = Token::ElementalTokenR.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::TemptWithVengeance
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens_arriving(you(), &ELEMENTAL, Amount::X, Arrival::NONE),
        Effect::Choice(ChoiceEffect::TemptWithTokens {
            token: &ELEMENTAL,
            count: Amount::X,
        }),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Tempting offer")])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
