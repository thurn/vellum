//! Which cards of a library the filter of a search describes.
//!
//! Implements: none. Evaluates the filter of a search (see CR 701.23a).

use vellum_card::{Stat, Words};

use crate::bitboard::Bitboard;
use crate::filter::{Evaluate, Filter};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// What a search's filter is read against beside the cards themselves.
pub(super) struct Described<L: Layout> {
    /// The value of X, if the filter's comparisons have one. Nothing is found without it.
    pub(super) x: Option<u32>,
    /// For a filter that compares names with other objects ([`Filter::compares_names`]), which
    /// only the resolution can read: the cards it accepted as the search began.
    named: Option<Bitboard<L::Slot>>,
    /// Cards of the library that earlier searches of the same instruction found and left there
    /// ([`Found::KeepWithoutShuffle`](vellum_card::Found::KeepWithoutShuffle)). None is found again.
    pub(super) kept: Bitboard<L::Slot>,
    /// Whether the search finds exactly two cards with different names, or none.
    pub(super) two: bool,
    /// Whether the search finds up to two cards sharing a land subtype (`Found::TappedSharingLandType`).
    pub(super) sharing_land_type: bool,
    /// The most that one number of the cards found may add up to, as "with total mana value 6
    /// or less" says.
    pub(super) total: Option<(Stat, u8)>,
}

impl<L: Layout> Described<L> {
    /// A filter that reads X alone.
    pub(super) fn by_x(x: u32) -> Self {
        Described {
            x: Some(x),
            named: None,
            kept: Bitboard::EMPTY,
            two: false,
            sharing_land_type: false,
            total: None,
        }
    }

    /// A filter that an instruction of the resolution searches `player`'s library with.
    pub(super) fn of(run: &Run<'_, '_, L>, player: Seat, filter: Filter, x: Option<u32>) -> Self {
        let named = filter.compares_names().then(|| {
            let library = run.state().zone(ZoneKey::Of(player, Zone::Library));
            run.scene().passing(library, filter)
        });
        Described {
            x,
            named,
            kept: Bitboard::EMPTY,
            two: false,
            sharing_land_type: false,
            total: None,
        }
    }

    /// The cards of `library` that the filter accepts, for `player`, who searches it.
    pub(super) fn among(
        &self,
        game: &Game<'_, L>,
        filter: Filter,
        library: Bitboard<L::Slot>,
        player: Seat,
        words: &Words,
    ) -> Bitboard<L::Slot> {
        let library = library & !self.kept;
        if let Some(named) = self.named {
            return named & library;
        }
        self.x.map_or(Bitboard::EMPTY, |x| {
            filter.select_x(game.state, game.table, library, player, words, x)
        })
    }
}
