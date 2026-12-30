// Generated from the card store by `just card header`: notes go below the end marker.
//! Scythe Specter {4}{B}{B}
//! Creature — Specter, 4/4
//!
//! Flying
//! Whenever this creature deals combat damage to a player, each opponent discards a card. Each
//! player who discarded a card with the greatest mana value among cards discarded this way loses
//! life equal to that mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The greatest mana value among cards discarded this way", of every player's discard.
const GREATEST: Amount =
    Amount::Greatest(Stat::ManaValue, &Objects::DiscardedBy(&Players::EachPlayer));

/// "Each player who discarded a card with the greatest mana value": each tied player is one. "You"
/// is the player asked about.
const DISCARDED_THE_GREATEST: Condition = Condition::Compare(
    Amount::Greatest(Stat::ManaValue, &Objects::DiscardedBy(&Players::You)),
    Comparison::AtLeast,
    GREATEST,
);

pub static CARD: CardDef = Printed::ScytheSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            discard(each_opponent(), 1),
            Effect::LoseLife {
                player: Players::Who(&Players::EachPlayer, &DISCARDED_THE_GREATEST),
                amount: GREATEST,
            },
        ])),
    ])
    .card();
