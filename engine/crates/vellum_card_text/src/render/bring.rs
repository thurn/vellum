//! Templates for [`Effect::Bring`](crate::Effect::Bring): a search that reaches outside the
//! game, exiling from a library until several cards match, and X/X tokens that arrive tapped or
//! attacking.

use super::Ctx;
use super::filters::Kind;
use super::words::{number, with_article};
use crate::effect::{Bring, Players};
use crate::filter::Filter;

impl Ctx {
    pub(super) fn bring(&mut self, bring: &Bring) -> Vec<String> {
        match *bring {
            Bring::SearchZonesOrOutside { filter } => self.search_or_outside(filter),
            Bring::ExileUntilCastOne {
                player,
                filter,
                matches,
                ..
            } => self.exile_until_cast_one(player, filter, matches),
            Bring::PlayFromOutsideThisTurn => {
                vec!["you may play a card you own from outside the game this turn".to_owned()]
            }
            Bring::ExchangeHandAndLibrary(player) => {
                let whose = self.possessive(player);
                vec![self.clause(player, ("exchange", "exchanges"), |_| {
                    format!("{whose} hand and library")
                })]
            }
            Bring::SizedTokensArriving(sized, arrival) => {
                vec![self.sized_tokens_arriving(sized, *arrival)]
            }
            Bring::ExileUntilLeaves { objects, anchor } => {
                let exile = self.acts(("exile", "exiles"), objects, "");
                vec![format!(
                    "{exile} until {} leaves the battlefield",
                    self.objects(anchor)
                )]
            }
        }
    }

    /// "Search your library, graveyard, and/or outside the game for an instant or sorcery card
    /// you own, reveal it, and put it into your hand. If you search your library this way,
    /// shuffle."
    fn search_or_outside(&mut self, filter: Filter) -> Vec<String> {
        let search = self.clause(Players::You, ("search", "searches"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "your library, graveyard, and/or outside the game for {} you own, reveal it, \
                 and put it into your hand",
                with_article(&noun)
            )
        });
        vec![
            search,
            "if you search your library this way, shuffle".to_owned(),
        ]
    }

    /// "Exile cards from the top of your library until you exile two nonland cards with mana
    /// value 4 or less. You may cast one of those two cards without paying its mana cost. Put
    /// one of them into your hand. Then put the other cards exiled this way on the bottom of
    /// your library in a random order."
    fn exile_until_cast_one(
        &mut self,
        player: Players,
        filter: Filter,
        matches: u8,
    ) -> Vec<String> {
        let count = number(matches);
        let whose = self.possessive(player);
        let cards = self.noun(filter, Kind::Card(None)).plural(Kind::Card(None));
        vec![
            self.clause(player, ("exile", "exiles"), |_| {
                format!("cards from the top of {whose} library until you exile {count} {cards}")
            }),
            format!("you may cast one of those {count} cards without paying its mana cost"),
            "put one of them into your hand".to_owned(),
            format!(
                "then put the other cards exiled this way on the bottom of {whose} library in a \
                 random order"
            ),
        ]
    }
}
