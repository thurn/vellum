// Generated from the card store by `just card header`: notes go below the end marker.
//! Mavren Fein, Dusk Apostle {2}{W}
//! Legendary Creature — Vampire Cleric, 2/2
//!
//! Whenever one or more nontoken Vampires you control attack, create a 1/1 white Vampire creature
//! token with lifelink.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mavren Fein, Dusk Apostle
const TRIGGER_0: Trigger = Trigger::attack_with(
    Players::You,
    Filter::All(&[
        Filter::Subtype(Subtype::Vampire),
        Filter::Not(&Filter::Token),
    ]),
    Declared::at_least(1),
);
static VAMPIRE: CardDef = Token::VampireTokenW.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::MavrenFeinDuskApostle
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &VAMPIRE, 1))])
    .card()
    .creating(&[&VAMPIRE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
