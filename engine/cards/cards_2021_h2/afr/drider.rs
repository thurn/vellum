// Generated from the card store by `just card header`: notes go below the end marker.
//! Drider {4}{B}
//! Creature — Elf Spider, 4/3
//!
//! Reach
//! Whenever this creature deals combat damage to a player, create a 2/1 black Spider creature token
//! with reach and menace.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Drider
static SPIDER: CardDef = Token::SpiderTokenB
    .keywords(Keywords::REACH.union(Keywords::MENACE))
    .card();

pub static CARD: CardDef = Printed::Drider
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &SPIDER,
            1,
        )),
    ])
    .card()
    .creating(&[&SPIDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
