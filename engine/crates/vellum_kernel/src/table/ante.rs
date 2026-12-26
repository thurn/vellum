//! Whether a game is played for ante, which its table says, and whether its cards need it to be.
//!
//! Implements: CR 407.1, CR 407.3

use vellum_card::CardDef;

use crate::fit::Misfit;
use crate::format::ZoneRule;
use crate::layout::Layout;
use crate::state::State;

use super::GameTable;

/// Whether a game is played for ante.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stakes {
    /// It isn't, as most games are.
    None,
    /// It isn't, and a deck or a sideboard has a card that only a game for ante may have
    /// ([`vellum_card::Ability::ONLY_FOR_ANTE`]), so no layout deals it yet.
    Needed,
    /// It is.
    Ante,
}

impl GameTable {
    /// Makes this a table for ante ([CR 407.1]): "Playing Magic games for ante is now
    /// considered an optional variation on the game". It is no [`crate::format::Format`],
    /// since games of several formats can be played for ante.
    ///
    /// [CR 407.1]: https://yawgatog.com/resources/magic-rules/#R4071
    pub fn play_for_ante(&mut self) {
        self.stakes = Stakes::Ante;
    }

    /// Whether the game is played for ante ([`GameTable::play_for_ante`]).
    #[inline]
    pub fn for_ante(&self) -> bool {
        self.stakes == Stakes::Ante
    }

    /// Whether the game has still to be made one for ante ([`GameTable::play_for_ante`]) before
    /// it can be dealt, since a deck or a sideboard has a card that no other game may have
    /// ([`vellum_card::Ability::ONLY_FOR_ANTE`]).
    pub fn needs_ante(&self) -> bool {
        self.stakes == Stakes::Needed
    }

    /// Whether layout `M` can deal the table as far as ante goes. No layout deals the
    /// shared-deck format for ante: a card in its library has no owner to ante it.
    pub(crate) fn ante_fits<M: Layout>(&self) -> Result<(), Misfit> {
        match self.stakes {
            // See CR 407.3: "When not playing for ante, players can’t include these cards in
            // their decks or sideboards".
            Stakes::Needed => Err(Misfit::NeedsAnte),
            Stakes::Ante if self.format.zones() == ZoneRule::SharedLibraryAndGraveyard => {
                Err(Misfit::AnteShared)
            }
            Stakes::Ante if !State::<M>::KEEPS_ANTE => Err(Misfit::Ante),
            Stakes::None | Stakes::Ante => Ok(()),
        }
    }
}

/// The stakes of a game before anything makes it one for ante, from the cards that each seat
/// starts it with, `held` as indices of `defs`.
pub(super) fn of_cards(defs: &[&'static CardDef], held: &[Vec<usize>]) -> Stakes {
    if (held.iter().flatten()).any(|&card| defs[card].is_only_for_ante()) {
        Stakes::Needed
    } else {
        Stakes::None
    }
}
