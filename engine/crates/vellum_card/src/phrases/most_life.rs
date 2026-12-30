//! "The player with the most life", where one player has more than each other.

use crate::{Amount, Comparison, Condition, Players};

/// A player has more life than each other player, read with that player as "you".
pub const HOLDS_MOST_LIFE: Condition = Condition::Compare(
    Amount::Life(Players::You),
    Comparison::MoreThan,
    Amount::Most(
        Players::EachOther(&Players::You),
        &Amount::Life(Players::You),
    ),
);

/// "The player with the most life", where that is one player: players tied for the most are none
/// of them, where [`Players::MostLife`] names them all.
pub const THE_PLAYER_WITH_MOST_LIFE: Players = Players::Who(&Players::EachPlayer, &HOLDS_MOST_LIFE);

/// "If a player has more life than each other player".
pub const A_PLAYER_HAS_MOST_LIFE: Condition = Condition::Compare(
    Amount::PlayersWho(Players::EachPlayer, &HOLDS_MOST_LIFE),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
