// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhang Liao, Hero of Hefei {4}{B}{B}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Whenever Zhang Liao deals damage to an opponent, that opponent discards a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZhangLiaoHeroOfHefei
    .abilities(&[Ability::triggered(&Trigger::DEALS_DAMAGE_TO_AN_OPPONENT)
        .effect(&discard(that_player(), 1))])
    .card();
