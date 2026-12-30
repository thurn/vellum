//! Flipping a number of coins its player chooses
//! ([`ChoiceEffect::FlipCoinsRange`](super::ChoiceEffect::FlipCoinsRange)), or two whose faces
//! matter ([`ChoiceEffect::FlipPair`](super::ChoiceEffect::FlipPair)).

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
    /// The most coins the player may choose to flip. Where it is `min`, nobody is asked.
    pub max: u8,
    /// Whether the instruction counts coin faces without wins or losses (CR 705.2).
    pub faces_only: bool,
    /// "For each flip you win" or "For each coin that comes up heads". `ThatMany` counts
    /// wins or heads according to the instruction.
    pub per_win: &'static Effect,
    /// "For each flip you lose", where `ThatMany` is how many flips were lost.
    pub per_lose: &'static Effect,
    /// "If you won [n] flips this way", and what is done then, after the other two.
    pub if_all_won: Option<(u8, &'static Effect)>,
}

impl CoinFlips {
    /// "Flip [n] coins. For each flip you win, [do this]": as many coins as the card says, so
    /// nobody is asked for a number, and nothing is done about the flips lost. Goblin Traprunner.
    pub const fn exactly(n: u8, per_win: &'static Effect) -> CoinFlips {
        CoinFlips {
            min: n,
            max: n,
            faces_only: false,
            per_win,
            per_lose: &Effect::NOTHING,
            if_all_won: None,
        }
    }

    /// "Flip [n] coins", then apply the instruction for each coin that comes up heads.
    pub const fn count_heads(n: u8, per_head: &'static Effect) -> CoinFlips {
        CoinFlips {
            faces_only: true,
            ..Self::exactly(n, per_head)
        }
    }

    /// How many coins are flipped, where the player does not choose ([`CoinFlips::exactly`]).
    pub const fn fixed(&self) -> Option<u8> {
        if self.min == self.max {
            Some(self.min)
        } else {
            None
        }
    }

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

    /// [`ChoiceEffect::FlipForOpponents`]: "flip a coin for each opponent you have", and what is
    /// done about the flips won and about the opponents whose flips were lost.
    pub const fn flip_for_opponents(won: &'static Effect, lost: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::FlipForOpponents { won, lost })
    }

    /// [`ChoiceEffect::FlipPair`]: "flip two coins", and what is done when they agree.
    pub const fn flip_pair(both_heads: &'static Effect, both_tails: &'static Effect) -> Effect {
        Effect::Choice(ChoiceEffect::FlipPair {
            both_heads,
            both_tails,
        })
    }
}
