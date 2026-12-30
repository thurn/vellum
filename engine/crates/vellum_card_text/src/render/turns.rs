//! The wordings of choices that players make in turn or for each other: a bidding of life
//! ([`ChoiceEffect::BidLife`](crate::ChoiceEffect::BidLife)), a redistribution of life totals
//! two players exiling a hand by turns, and numbers that all players reveal.

use super::Ctx;
use crate::effect::{Amount, ChoiceEffect, Effect, NumberRank, Players, Recipients};

pub(super) fn bidding() -> String {
    "each player may bid life. you start the bidding with a bid of any number. in turn order, \
     each player may top the high bid. the bidding ends if the high bid stands"
        .to_owned()
}

pub(super) fn redistributing() -> String {
    "redistribute any number of players' life totals".to_owned()
}

pub(super) fn revealing_numbers() -> String {
    "each player secretly chooses a number 0 or greater, then all players reveal those numbers \
     simultaneously and determine the highest and lowest numbers revealed this way"
        .to_owned()
}

/// "Each player hides at least one item", and what the numbers of items then cost.
pub(super) fn hiding_items(least: u16) -> String {
    let count = u8::try_from(least).map_or_else(|_| least.to_string(), super::words::number);
    let items = if least == 1 { "item" } else { "items" };
    format!(
        "each player hides at least {count} {items}, then all players reveal them \
         simultaneously. Each player loses life equal to the number of items they revealed. The \
         player who revealed the fewest items then loses half their life, rounded up. If two or \
         more players are tied for fewest, each loses half their life, rounded up"
    )
}

impl Ctx {
    /// "[This] deals damage equal to the highest number to each player who chose that number", after
    /// the numbers are revealed, and the instructions that follow it.
    pub(super) fn highest_number_damaged(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let &[
            Effect::Choice(ChoiceEffect::EachPlayerRevealsSecretNumber),
            Effect::DealDamage {
                to: Recipients::Players(to @ Players::WithNumber(NumberRank::Highest)),
                amount: Amount::ThatMany,
            },
            ref rest @ ..,
        ] = effects
        else {
            return None;
        };
        self.this_named.set(true);
        let (source, to) = (self.this_word(), self.player(to));
        let mut clauses = vec![
            revealing_numbers(),
            format!("{source} deals damage equal to the highest number to {to}"),
        ];
        clauses.extend(self.sequence(rest));
        Some(clauses)
    }

    /// "Target opponent reveals their hand. That player exiles a card from it, then you exile a
    /// card from it."
    pub(super) fn exiles_in_turns(&mut self, player: Players) -> String {
        let who = self.player(player);
        let poss = self.possessive(player);
        format!(
            "{who} reveals {poss} hand. that player exiles a card from it, then you exile a \
             card from it. repeat this process until all cards in that hand have been exiled. \
             that player returns the cards they exiled this way to their hand and puts the rest \
             into their graveyard"
        )
    }
}
