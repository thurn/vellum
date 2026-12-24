// Generated from the card store by `just card header`: notes go below the end marker.
//! Hour of Victory {2}{B}
//! Enchantment
//!
//! Start your engines!
//! When this enchantment enters, create a 2/2 black Zombie creature token.
//! Max speed — {1}{B}, Sacrifice this enchantment: Search your library for a card, put it into your
//! hand, then shuffle. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Hour of Victory
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::HourOfVictory
    .abilities(&[
        Ability::start_your_engines(),
        when_enters(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::max_speed(
            Ability::activated(Cost::of(mana("{1}{B}"), &[CostPart::SACRIFICE]))
                .as_a_sorcery()
                .effect(&search(you(), Filter::Any, Found::ToHand)),
        ),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
