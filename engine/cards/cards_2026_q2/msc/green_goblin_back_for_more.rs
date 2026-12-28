// Generated from the card store by `just card header`: notes go below the end marker.
//! Green Goblin, Back for More {3}{B}{B}
//! Legendary Creature — Goblin Human Villain, 4/4
//!
//! Flying, menace
//! At the beginning of combat on your turn, you may discard a card. If you do, each opponent
//! discards a card.
//! Mayhem {3}{B}{B} (You may cast this card from your graveyard for {3}{B}{B} if you discarded it
//! this turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreenGoblinBackForMore
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &discard(each_opponent(), 1)),
            ]),
        ),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Mayhem, mana("{3}{B}{B}"))])
    .card();
