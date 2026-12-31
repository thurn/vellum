//! The Attraction decks of a table, and which printing each game index is.
//!
//! Implements: CR 718.3
//!
//! [CR 718.3]: https://yawgatog.com/resources/magic-rules/#R7183

use vellum_card::{AttractionCard, AttractionPrint, CardDef, Lights, Supplement};

use super::cards::CardTable;
use super::{GameTable, TableError};
use crate::format::{Format, ZoneRule};
use crate::ids::{CardId, Seat};

/// The printings that the players of a table bring.
#[derive(Clone, Debug, Default)]
pub(super) struct Attractions {
    /// Each seat's Attraction deck as game indices, in the order it was submitted in.
    decks: Vec<Vec<usize>>,
    /// The printing that each of those game indices is.
    prints: Vec<(usize, AttractionPrint)>,
}

impl Attractions {
    /// Gives each printing of `supplements` a game index of its own, after those `defs` has.
    pub(super) fn gather(
        format: Format,
        cards: &'static CardTable,
        supplements: &[Supplement<'_>],
        defs: &mut Vec<&'static CardDef>,
    ) -> Result<Self, TableError> {
        let mut gathered = Self::default();
        if supplements.iter().all(|given| given.attractions.is_empty()) {
            return Ok(gathered);
        }
        // The slots after each player's own library are the shared library's there.
        if format.zones() == ZoneRule::SharedLibraryAndGraveyard {
            return Err(TableError::SharedSupplements);
        }
        for given in supplements {
            let mut deck = Vec::with_capacity(given.attractions.len());
            for &print in given.attractions {
                let known = gathered.prints.iter().find(|&&(_, known)| known == print);
                let index = if let Some(&(index, _)) = known {
                    index
                } else {
                    let card =
                        (cards.attraction(print)).ok_or(TableError::UnknownAttraction(print))?;
                    let def = (cards.get(card.name)).ok_or(TableError::UnknownCard(card.name))?;
                    defs.push(def);
                    gathered.prints.push((defs.len() - 1, print));
                    defs.len() - 1
                };
                deck.push(index);
            }
            gathered.decks.push(deck);
        }
        Ok(gathered)
    }
}

impl GameTable {
    /// Whether any player brings an Attraction deck.
    #[inline]
    pub fn has_attractions(&self) -> bool {
        !self.attractions.prints.is_empty()
    }

    /// How many cards `player`'s Attraction deck has as the game begins.
    #[inline]
    pub fn attraction_count(&self, player: Seat) -> usize {
        self.attractions
            .decks
            .get(player.index())
            .map_or(0, Vec::len)
    }

    /// `player`'s Attraction deck as game indices, in the order it was submitted in.
    pub fn attraction_deck<C: CardId>(&self, player: Seat) -> impl Iterator<Item = C> + '_ {
        (self.attractions.decks.get(player.index()).into_iter())
            .flatten()
            .map(|&index| C::from_index(index))
    }

    /// The printing that the game index `card` is, if it is an Attraction that a player brought.
    pub fn attraction_print<C: CardId>(&self, card: C) -> Option<AttractionPrint> {
        (self.attractions.prints.iter())
            .find(|&&(index, _)| index == card.index())
            .map(|&(_, print)| print)
    }

    /// The catalog's record of the printing that the game index `card` is.
    pub fn attraction_card<C: CardId>(&self, card: C) -> Option<&'static AttractionCard> {
        self.cards.attraction(self.attraction_print(card)?)
    }

    /// The numbers lit up on the game index `card`: none for a card that is no Attraction.
    pub fn attraction_lights<C: CardId>(&self, card: C) -> Lights {
        self.attraction_card(card)
            .map_or(Lights::NONE, |card| card.lights)
    }
}
