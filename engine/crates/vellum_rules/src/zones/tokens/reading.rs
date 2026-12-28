//! The copiable values of a token as the text that creates it defines them.
//!
//! Implements: none. The parent module declares the rules of tokens (CR 111).

use vellum_card::{AddedToken, Words};

use crate::additions::Addition;
use crate::card::CardDef;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::query::Copiable;
use crate::state::State;
use crate::table::GameTable;

/// The copiable values of a predefined token (see [CR 111.10]), which the game's table holds as it
/// holds a card. A token that a keyword action's rule defines is this one, since no words of a card
/// define it. One that a card's text defines is read through the changes of that text
/// ([`ReadToken`]).
///
/// # Panics
///
/// If the table lacks it: a card's tokens must be listed in its `tokens`.
///
/// [CR 111.10]: https://yawgatog.com/resources/magic-rules/#R11110
pub fn predefined<L: Layout>(t: &GameTable, def: &'static CardDef) -> Copiable<L> {
    let card = t.index_of(def);
    Copiable::of_card(card.expect("a token missing from its card's tokens"))
}

/// A token that the text of a card defines, with the text changes of that card: the colors and
/// subtypes the token prints, and the words its own abilities name, are words of that text (see
/// [CR 612.1]): "Some continuous effects change an object’s text."
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct ReadToken {
    pub token: AddedToken,
    pub words: Words,
}

impl ReadToken {
    /// The values of the token but for the words its abilities are read through, which only the
    /// state can keep ([`ReadToken::made`]): enough to ask what the token is.
    #[inline]
    pub(crate) fn values<L: Layout>(self, t: &GameTable) -> Result<Copiable<L>, Full> {
        predefined(t, self.token.0).read_through(t, &self.words)
    }

    /// The values that the token is created with. One test while the text is as printed.
    #[inline]
    pub(crate) fn made<L: Layout>(
        self,
        s: &mut State<L>,
        t: &GameTable,
    ) -> Result<Copiable<L>, Full> {
        let values = self.values(t)?;
        if self.words.is_none() {
            Ok(values)
        } else {
            self.keeping_words(s, values)
        }
    }

    /// `values` with the words its abilities are read through, where they name a changed one.
    #[cold]
    #[inline(never)]
    fn keeping_words<L: Layout>(
        self,
        s: &mut State<L>,
        values: Copiable<L>,
    ) -> Result<Copiable<L>, Full> {
        if !self.token.0.abilities_name_changed(&self.words) {
            return Ok(values);
        }
        let kept = s.capture_ability_words(self.words)?;
        values.with_addition(Addition::read_words(kept))
    }
}

/// The copiable values of `token` as the resolving spell or ability that creates it defines them.
#[inline]
pub(super) fn defined<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
) -> Result<Copiable<L>, Full> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let token = AddedToken(token);
    ReadToken { token, words }.made(game.state, game.table)
}
