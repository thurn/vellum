//! "The player who has the most cards in hand", where one player has more than each other.

use crate::effect::build::hand_of;
use crate::{Amount, Comparison, Condition, Players};

/// A player has more cards in hand than each other player, read with that player as "you".
pub const HOLDS_MOST_CARDS: Condition = Condition::Compare(
    Amount::Count(&hand_of(&Players::You)),
    Comparison::MoreThan,
    Amount::Most(
        Players::EachOther(&Players::You),
        &Amount::Count(&hand_of(&Players::You)),
    ),
);

/// "The player who has the most cards in hand", where that is one player: players tied for the
/// most are none of them.
pub const THE_PLAYER_WITH_MOST_CARDS: Players =
    Players::Who(&Players::EachPlayer, &HOLDS_MOST_CARDS);

/// "If a player has more cards in hand than each other player".
pub const A_PLAYER_HAS_MOST_CARDS: Condition = Condition::Compare(
    Amount::PlayersWho(Players::EachPlayer, &HOLDS_MOST_CARDS),
    Comparison::AtLeast,
    Amount::Fixed(1),
);
