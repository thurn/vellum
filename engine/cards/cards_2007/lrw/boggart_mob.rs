// Generated from the card store by `just card header`: notes go below the end marker.
//! Boggart Mob {3}{B}
//! Creature — Goblin Warrior, 5/5
//!
//! Champion a Goblin (When this enters, sacrifice it unless you exile another Goblin you control.
//! When this leaves the battlefield, that card returns to the battlefield.)
//! Whenever a Goblin you control deals combat damage to a player, you may create a 1/1 black Goblin
//! Rogue creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Boggart Mob
use vellum_card::{Dealing, DealtTo, Subject};
static GOBLIN_ROGUE: CardDef = Token::GoblinRogueToken.card();

pub static CARD: CardDef = Printed::BoggartMob
    .abilities(&[
        Ability::champion(&Effect::Keyword(&KeywordEffect::Champion {
            filter: &Filter::Subtype(Subtype::Goblin),
        })),
        Ability::champion_return(),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Subtype(Subtype::Goblin),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&may(you(), &create_tokens(you(), &GOBLIN_ROGUE, 1))),
    ])
    .card()
    .creating(&[&GOBLIN_ROGUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
