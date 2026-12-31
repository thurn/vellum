//! The memo of a card with an Astrotorium back ([`Memo::Attraction`]).
//!
//! Implements: none. Reads and writes where such a card is kept ([`crate::attractions`]).

use super::{Kinds, Memo};
use crate::attractions::AttractionPlace;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::State;
use vellum_card::Zone;

impl<L: Layout> State<L> {
    /// Where the card in `slot` is kept, if it has an Astrotorium back. In a layout that keeps no
    /// command zone this is no code, and in a game without such a card one AND.
    #[inline]
    pub fn attraction_place(&self, slot: L::Slot) -> Option<AttractionPlace> {
        if !Self::KEEPS_COMMAND_ZONE {
            return None;
        }
        self.memos.find(Kinds::MORPHED, slot, |memo| {
            if let Memo::Attraction(place) = memo {
                Some(place)
            } else {
                None
            }
        })
    }

    /// Every card with an Astrotorium back and where it is kept, in the order they came there.
    pub(crate) fn attraction_places(&self) -> impl Iterator<Item = (L::Slot, AttractionPlace)> {
        let entries = if Self::KEEPS_COMMAND_ZONE {
            self.memos.of(Kinds::MORPHED)
        } else {
            &[]
        };
        entries.iter().filter_map(|entry| {
            if let Memo::Attraction(place) = entry.memo {
                Some((entry.slot, place))
            } else {
                None
            }
        })
    }

    /// Whether the game has a card with an Astrotorium back.
    #[inline]
    pub fn has_attraction_cards(&self) -> bool {
        Self::KEEPS_COMMAND_ZONE && self.attraction_places().next().is_some()
    }

    /// Notes that the card in `slot`, which has an Astrotorium back, is kept in `place` now.
    pub(crate) fn set_attraction_place(&mut self, slot: L::Slot, place: AttractionPlace) {
        for entry in self.memos.entries.as_mut_slice() {
            if entry.slot == slot && matches!(entry.memo, Memo::Attraction(_)) {
                entry.memo = Memo::Attraction(place);
            }
        }
    }

    /// Keeps the memo of a card with an Astrotorium back that is moving to `to`, which the
    /// end of the object it was took with the rest (see [CR 400.7]): the back is the card's, not
    /// the object's. A card that leaves the game with its owner needs none.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    pub(crate) fn keep_attraction_back(&mut self, slot: L::Slot, to: Zone) -> Result<(), Full> {
        let place = match to {
            Zone::Nowhere => return Ok(()),
            Zone::Command => AttractionPlace::Junkyard,
            Zone::Library
            | Zone::Hand
            | Zone::Battlefield
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Stack
            | Zone::Merged
            | Zone::Outside
            | Zone::Ante => AttractionPlace::Opened,
        };
        self.remember(slot, Memo::Attraction(place))
    }
}
