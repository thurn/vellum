//! The wordings of choices that players make in turn or for each other: a bidding of life
//! ([`ChoiceEffect::BidLife`](crate::ChoiceEffect::BidLife)), a redistribution of life totals
//! and two players exiling a hand by turns.

use super::Ctx;
use crate::effect::Players;

pub(super) fn bidding() -> String {
    "each player may bid life. you start the bidding with a bid of any number. in turn order, \
     each player may top the high bid. the bidding ends if the high bid stands"
        .to_owned()
}

pub(super) fn redistributing() -> String {
    "redistribute any number of players' life totals".to_owned()
}

impl Ctx {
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
