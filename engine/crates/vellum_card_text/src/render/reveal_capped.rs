//! Templates for the instructions that reveal or exile from the top of a library until one of two
//! things stops them.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::effect::{Amount, Players, RevealCapped, RevealSelection};
use crate::filter::Filter;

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

    /// Renders [`crate::ChoiceEffect::RevealUntilMatches`]:
    /// - `AllMatches`: Kindred Summons
    /// - `AnyMatches`: Aurora Awakener
    /// - `OnePerColor`: Sanar, Innovative First-Year
    pub(super) fn reveal_until_matches(
        &mut self,
        count: Amount,
        filter: Filter,
        take: RevealSelection,
        shuffle_rest: bool,
    ) -> String {
        let kind = Kind::Card(None);
        let plural = self.noun(filter, kind).plural(kind);
        let where_x = self.amount(count);
        let reveal = format!(
            "reveal cards from the top of your library until you reveal X {plural}, \
             where X is {where_x}"
        );
        match take {
            RevealSelection::AllMatches => {
                let rest = if shuffle_rest {
                    "shuffle the rest of the revealed cards into your library"
                } else {
                    "put the rest of the revealed cards on the bottom of your library in a random order"
                };
                format!("{reveal}. Put those cards onto the battlefield, then {rest}")
            }
            RevealSelection::AnyMatches => {
                let rest = if shuffle_rest {
                    "shuffle the rest of the revealed cards into your library"
                } else {
                    "put the rest of the revealed cards on the bottom of your library in a random order"
                };
                format!(
                    "{reveal}. Put any number of those {plural} onto the battlefield, then {rest}"
                )
            }
            RevealSelection::OnePerColor(_) => {
                let tail = if shuffle_rest { ". Then shuffle" } else { "" };
                format!(
                    "{reveal}. For each of those colors, you may exile a card of that color from \
                     among the revealed cards{tail}"
                )
            }
        }
    }
}
