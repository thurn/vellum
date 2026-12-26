//! Flipping a number of coins its player chooses
//! ([`ChoiceEffect::FlipCoinsRange`](super::ChoiceEffect::FlipCoinsRange)).

use super::{ChoiceEffect, Effect};

/// "Choose a number between [min] and [max]. Flip that many coins. For each flip you win, [do
/// this]. For each flip you lose, [do that]. If you won [n] flips this way, [do something else]",
/// of the ability's controller. Yusri, Fortune's Flame.
///
/// Every coin is flipped before anything is done about any of them. What is done for each flip won
/// is one instruction done once, for all of them: it reads how many as
/// [`Amount::ThatMany`](super::Amount::ThatMany), so three flips lost are one event of 6 damage and
/// not three of 2. It is left out when there are none.
#[derive(Clone, Copy, Debug)]
pub struct CoinFlips {
    /// The fewest coins the player may choose to flip, at least one.
    pub min: u8,
    /// The most coins the player may choose to flip.
    pub max: u8,
    /// "For each flip you win", where `ThatMany` is how many flips were won.
    pub per_win: &'static Effect,
    /// "For each flip you lose", where `ThatMany` is how many flips were lost.
    pub per_lose: &'static Effect,
    /// "If you won [n] flips this way", and what is done then, after the other two.
    pub if_all_won: Option<(u8, &'static Effect)>,
}

impl CoinFlips {
    /// What the flips can lead to, in the order it is done.
    pub const fn outcomes(&self) -> [&'static Effect; 3] {
        let all_won = match self.if_all_won {
            Some((_, effect)) => effect,
            None => &Effect::NOTHING,
        };
        [self.per_win, self.per_lose, all_won]
    }
}

impl Effect {
    /// [`CoinFlips`]: "choose a number between [min] and [max]. Flip that many coins", and what is
    /// done about them.
    pub const fn flip_coins(flips: &'static CoinFlips) -> Effect {
        Effect::Choice(ChoiceEffect::FlipCoinsRange(flips))
    }
}
