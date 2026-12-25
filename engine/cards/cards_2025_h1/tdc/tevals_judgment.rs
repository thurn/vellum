// Generated from the card store by `just card header`: notes go below the end marker.
//! Teval's Judgment {2}{B}
//! Enchantment
//!
//! Whenever one or more cards leave your graveyard, choose one that hasn't been chosen this turn —
//! • Draw a card.
//! • Create a Treasure token.
//! • Create a 2/2 black Zombie Druid creature token.
// End of the generated card header.
// Provisional (unread f43f8ab5a4ad, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Teval's Judgment
use crate::tokens::TREASURE;
static ZOMBIE_DRUID: CardDef = Token::ZombieDruidToken.card();

pub static CARD: CardDef = Printed::TevalsJudgment
    .abilities(&[Ability::triggered(
        &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
    )
    .choosing(&Modal::choose(
        ModeCount::ONE_UNCHOSEN_THIS_TURN,
        &[
            Mode::new(&draw(you(), 1), &[]),
            Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
            Mode::new(&create_tokens(you(), &ZOMBIE_DRUID, 1), &[]),
        ],
    ))])
    .card()
    .creating(&[&TREASURE, &ZOMBIE_DRUID]);
