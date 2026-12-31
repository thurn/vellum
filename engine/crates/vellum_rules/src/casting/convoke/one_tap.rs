//! Whether a spell with convoke stays payable once one more creature is tapped for it.
//!
//! Implements: none. The module above declares the rules of convoke.

use super::{ForObjects, Rest, kinds};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Funds};
use crate::state::State;
use crate::table::GameTable;

/// What the payment of a spell or ability by the part at `index` has before one more of the
/// creatures in `able` is tapped.
pub(super) struct OneTap<'a, L: Layout> {
    pub(super) t: &'a GameTable,
    pub(super) player: Seat,
    pub(super) index: u8,
    pub(super) funds: &'a Funds<L>,
    pub(super) paying: mana::Paying<L>,
    pub(super) able: Bitboard<L::Slot>,
    /// What the other parts of the cost tap, which pays for none of it.
    pub(super) spent: Bitboard<L::Slot>,
    pub(super) rest: Rest<'a, L>,
}

impl<L: Layout> OneTap<'_, L> {
    /// Whether mana and the other creatures can pay `left`, what is left once the creature in `slot`
    /// is tapped, with the other parts of the cost payable after.
    pub(super) fn leaves_payable(
        &self,
        s: &State<L>,
        slot: L::Slot,
        left: ForObjects<L>,
    ) -> Result<bool, Full> {
        let (t, paying) = (self.t, self.paying);
        // Convoke taps one creature (see CR 702.51a). Excluding the whole slot would also
        // exclude every other token in its stack, unlike the split in `pay_with`.
        let after;
        let remaining;
        let (state, funds, tapped) = if s.has_stacks() && s.multiplicity(slot) > 1 {
            after = super::super::parts::after_tapping_one(s, t, slot)?;
            remaining = Funds::of(&after, t, self.player)?;
            (&after, &remaining, Bitboard::EMPTY)
        } else {
            (s, self.funds, Bitboard::single(slot))
        };
        let able = self.able & !tapped;
        let exclude = self.spent | tapped;
        let pays = |s: &State<L>, funds: &Funds<L>, exclude| {
            let kinds = |o| kinds(s, self.index, o);
            left.pays_with_objects(s, t, funds, exclude, paying, able, &kinds)
        };
        let Some(other) = self.rest.other else {
            return Ok(pays(state, funds, exclude));
        };
        let exclude = exclude | self.rest.held;
        let sparing = |s: &State<L>, funds: &Funds<L>, spared| pays(s, funds, exclude | spared);
        other.leaves_rest(state, t, funds, exclude, paying, left, &sparing)
    }
}
