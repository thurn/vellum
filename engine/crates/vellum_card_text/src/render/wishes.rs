//! "You may reveal a sorcery card you own from outside the game and put it into your hand": the
//! cards brought in from outside the game.

use super::Ctx;
use super::filters::Kind;
use super::words::with_article;
use crate::effect::Players;
use crate::filter::Filter;
use crate::ids::Zone;

impl Ctx {
    /// "You may put a card you own from outside the game on top of your library", or "into your
    /// hand".
    pub(super) fn wish_unrevealed(&mut self, filter: Filter, to: Zone) -> String {
        let place = if to == Zone::Library {
            "on top of your library"
        } else {
            "into your hand"
        };
        self.may = true;
        self.clause(Players::You, ("put", "puts"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "{} you own from outside the game {place}",
                with_article(&noun)
            )
        })
    }

    /// "Put a card you own from outside the game into your hand", which the player must do.
    pub(super) fn put_from_outside(&mut self, filter: Filter) -> String {
        self.clause(Players::You, ("put", "puts"), |c| {
            let noun = c.noun(filter, Kind::Card(None)).singular(Kind::Card(None));
            format!(
                "{} you own from outside the game into your hand",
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
