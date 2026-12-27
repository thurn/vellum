// Generated from the card store by `just card header`: notes go below the end marker.
//! Creeping Dread {3}{B}
//! Enchantment
//!
//! At the beginning of your upkeep, each player discards a card. Each opponent who discarded a card
//! that shares a card type with the card you discarded loses 3 life. (Players reveal the discarded
//! cards simultaneously.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A card that shares a card type with the card you discarded", of the opponent being asked. A
/// player who had no card to discard leaves nothing to share a type with.
const LIKE_YOURS: Objects = Objects::Matching(
    &Objects::DiscardedBy(&Players::ThatPlayer),
    Filter::SharesCardTypeWith(&Objects::DiscardedBy(&Players::You)),
);

pub static CARD: CardDef = Printed::CreepingDread
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            discard(each_player(), 1),
            for_each_player(
                each_opponent(),
                &if_then(exists(&LIKE_YOURS), &lose_life(that_player(), 3)),
            ),
        ])),
    ])
    .card();
