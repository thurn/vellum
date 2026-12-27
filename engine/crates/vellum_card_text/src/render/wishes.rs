//! "You may reveal a sorcery card you own from outside the game and put it into your hand": the
//! cards brought in from outside the game.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::effect::Players;
use crate::filter::Filter;

impl Ctx {
    /// "You may put a card you own from outside the game on top of your library".
    pub(super) fn wish_onto_library(&mut self, filter: Filter) -> String {
        self.may = true;
        self.clause(Players::You, ("put", "puts"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "{} you own from outside the game on top of your library",
                with_article(&noun)
            )
        })
    }

    /// "You may reveal a sorcery card you own from outside the game and put it into your
    /// hand."
    pub(super) fn wish(&mut self, filter: Filter) -> Vec<String> {
        self.may = true;
        vec![self.clause(Players::You, ("reveal", "reveals"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "{} you own from outside the game and put it into your hand",
                with_article(&noun)
            )
        })]
    }
}
