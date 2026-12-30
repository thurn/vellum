//! "An opponent's life total is less than half their starting life total".

use crate::{Amount, Comparison, Condition, Players};

/// A player's life total is less than half their starting life total, read with that player as
/// "you". Twice the life total is compared, because half of an odd starting life total is not
/// rounded: 20 is less than half of 41.
pub const IS_BELOW_HALF_LIFE: Condition = Condition::Compare(
    Amount::Times(2, &Amount::Life(Players::You)),
    Comparison::LessThan,
    Amount::StartingLife(Players::You),
);

/// "Your life total is less than or equal to half your starting life total". Twice the life total is
/// compared, as in [`IS_BELOW_HALF_LIFE`]. Bane, Lord of Darkness.
pub const IS_AT_MOST_HALF_LIFE: Condition = Condition::Compare(
    Amount::Times(2, &Amount::Life(Players::You)),
    Comparison::AtMost,
    Amount::StartingLife(Players::You),
);

/// "For each opponent whose life total is less than half their starting life total". Anya,
/// Merciless Angel.
pub const OPPONENTS_BELOW_HALF_LIFE: Amount =
    Amount::PlayersWho(Players::EachOpponent, &IS_BELOW_HALF_LIFE);

/// "As long as an opponent's life total is less than half their starting life total".
pub const AN_OPPONENT_IS_BELOW_HALF_LIFE: Condition = Condition::Compare(
    OPPONENTS_BELOW_HALF_LIFE,
    Comparison::AtLeast,
    Amount::Fixed(1),
);
