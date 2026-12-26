//! The one batch in which a check of state-based actions moves its permanents, and why each
//! object of a batch moves.
//!
//! Implements: none. [`super`] runs the zone change itself, and see CR 704.3 for the batch.

use super::{Entry, Reason, Sink, move_batch_with_reasons};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zone::Place;

/// Reasons for a batch, including simultaneous sacrifices and exiles (see CR 704.3).
#[derive(Clone, Copy)]
pub(super) struct MoveReasons<'a, S: SlotId> {
    pub(super) ordinary: Reason,
    pub(super) special: Option<&'a StateMoves<S>>,
}

pub(super) struct StateMoves<S: SlotId> {
    pub(super) sacrifices: Bitboard<S>,
    pub(super) exile: Bitboard<S>,
}

impl<S: SlotId> MoveReasons<'_, S> {
    #[inline]
    pub(super) fn for_slot(self, slot: S) -> Reason {
        if let Some(moves) = self.special {
            if moves.exile.contains(slot) {
                return Reason::Exile;
            }
            if moves.sacrifices.contains(slot) {
                return Reason::Sacrifice;
            }
        }
        self.ordinary
    }
}

/// Moves permanents simultaneously as state-based actions, preserving which were sacrificed.
#[cold]
#[inline(never)]
pub fn move_state_based<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    graveyard: Bitboard<L::Slot>,
    sacrifices: Bitboard<L::Slot>,
) -> Result<(), Full> {
    move_with_exile(s, t, sink, graveyard, sacrifices, Bitboard::EMPTY)
}

/// See CR 704.3. A loss replacement may exile its source in the same event that
/// other permanents die. A single batch lets leave triggers see all of them.
pub(crate) fn move_with_exile<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    graveyard: Bitboard<L::Slot>,
    sacrifices: Bitboard<L::Slot>,
    exile: Bitboard<L::Slot>,
) -> Result<(), Full> {
    move_batch_with_reasons::<L, false>(
        s,
        t,
        sink,
        graveyard | exile,
        Zone::Graveyard,
        Place::Top,
        MoveReasons {
            ordinary: Reason::StateBased,
            special: Some(&StateMoves { sacrifices, exile }),
        },
        Entry::default(),
    )
}
