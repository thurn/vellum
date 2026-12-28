//! The token that recruit creates and its instruction. [`crate::tokens`] exports both.

use crate::Token;
use vellum_card::{CardDef, Effect, KeywordEffect, Players};

// Token printings as made by: Patient Instructor

/// The 1/1 white Human Soldier creature token that recruit creates
/// ([CR 701.70a](https://yawgatog.com/resources/magic-rules/#R70170a)).
pub static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

static RECRUIT: KeywordEffect = KeywordEffect::Recruit {
    player: Players::You,
    token: &HUMAN_SOLDIER,
};

/// "Recruit" ([`KeywordEffect::Recruit`]), as Patient Instructor and The Queen of Dale say. A card
/// with it lists [`HUMAN_SOLDIER`] among the tokens it creates.
pub const fn recruit() -> Effect {
    Effect::Keyword(&RECRUIT)
}
