// Generated from the card store by `just card header`: notes go below the end marker.
//! Ulamog's Dreadsire {10}
//! Creature — Eldrazi, 10/10
//!
//! Vigilance
//! Ward—Sacrifice a permanent with mana value 1 or greater.
//! {T}: Create a 10/10 colorless Eldrazi creature token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ulamog's Dreadsire
static ELDRAZI: CardDef = Token::EldraziToken.card();

pub static CARD: CardDef = Printed::UlamogsDreadsire
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice(mana_value_at_least(
            1,
        ))])),
        Ability::activated(Cost::TAP).effect(&create_tokens(you(), &ELDRAZI, 1)),
    ])
    .card()
    .creating(&[&ELDRAZI]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
