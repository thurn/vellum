//! Templates for the instructions that reveal or exile from the top of a library until one of two
//! things stops them.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::effect::{Amount, Players, RevealCapped};

/// "Each player exiles the top card of their library ... until the tie is broken"
/// ([`crate::ChoiceEffect::GreatestExiledTakesExtraTurn`]).
pub(super) const GREATEST_EXILED: &str = "each player exiles the top card of their library. The \
    player who exiled the card with the greatest mana value takes an extra turn after this one. \
    If two or more players' cards are tied for greatest, the tied players repeat this process \
    until the tie is broken";

impl Ctx {
    /// "Target opponent reveals cards from the top of their library until an artifact card or X
    /// cards are revealed, whichever comes first. If an artifact card is revealed this way, put
    /// it onto the battlefield under your control. Put the rest of the revealed cards into that
    /// player's graveyard."
    pub(super) fn reveal_until_capped(&mut self, capped: RevealCapped) -> String {
        let RevealCapped {
            player,
            filter,
            cards,
            then,
        } = capped;
        let mut noun = String::new();
        let reveal = self.clause(player, ("reveal", "reveals"), |c| {
            let library = c.possessive(player);
            let kind = Kind::Card(None);
            noun = with_article(&c.noun(filter, kind).singular(kind));
            let count = if cards == Amount::X {
                "X".to_owned()
            } else {
                c.amount(cards)
            };
            format!(
                "cards from the top of {library} library until {noun} or {count} cards are \
                 revealed, whichever comes first"
            )
        });
        let found = self.put_to(Players::You, then.found);
        let graveyard = if player == Players::You {
            "your"
        } else {
            "that player's"
        };
        format!(
            "{reveal}. If {noun} is revealed this way, put it {found}. Put the rest of the \
             revealed cards into {graveyard} graveyard"
        )
    }
}
