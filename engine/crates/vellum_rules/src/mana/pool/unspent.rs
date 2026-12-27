//! The funds of a player who activates no mana ability: only the mana they have not spent.
//!
//! Implements: none. Builds the funds that the parent module checks costs against.

use super::shares::Shares;
use super::{Funds, Supply};
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;

impl<L: Layout> Funds<L> {
    /// The mana `player` has not spent, and none that a mana ability would make.
    #[cold]
    #[inline(never)]
    pub(crate) fn unspent(s: &State<L>, player: Seat) -> Funds<L> {
        let units = Supply::<L>::from_pool::<L>(&s.player(player).mana().amounts());
        Funds {
            player,
            may_have_rich: false,
            slots: Bitboard::EMPTY,
            all: units.groups(),
            units,
            shares: Shares::default(),
            amounts: false,
        }
    }
}
