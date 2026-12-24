// Generated from the card store by `just card header`: notes go below the end marker.
//! Krenko, Mob Boss {2}{R}{R}
//! Legendary Creature — Goblin Warrior, 3/3
//!
//! {T}: Create X 1/1 red Goblin creature tokens, where X is the number of Goblins you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Krenko, Mob Boss
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::KrenkoMobBoss
    .abilities(&[Ability::activated(Cost::TAP)
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &GOBLIN,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        ))])
    .card()
    .creating(&[&GOBLIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
