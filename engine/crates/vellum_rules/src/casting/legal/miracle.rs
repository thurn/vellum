//! Whether a card could be cast for a miracle cost, which an agent asks before it reveals the card.
//!
//! Implements: none. [`crate::keywords::miracle`] implements miracle (see CR 702.94).

use super::super::costs::{From, Only};
use super::{Situation, cast_options};
use crate::bitboard::Bitboard;
use crate::decision::{OPTIONS, Opt};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::State;
use crate::table::GameTable;

/// Whether `player` could cast the card in `slot` for its miracle cost now, as miracle's
/// triggered ability would offer it, whatever its targets: what the rollout policy reads
/// before it reveals a card with miracle. A card it cannot tell about is castable.
pub fn miracle_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    let payable = |only| {
        let now = Situation::<L, false>::of(player);
        let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
        let from = From::resolution(crate::card::CastTerms::PLAIN, Some(only));
        let card = Bitboard::single(slot);
        let found = cast_options::<L, false, false>(s, t, &now, card, from, &mut out);
        found.is_err() || now.complete().is_err() || !out.is_empty()
    };
    payable(Only::Option(crate::card::OptionKind::Miracle))
        || crate::keywords::miracle::given(s, t, slot)
            .any(|(_, number)| payable(Only::GivenMiracle(number)))
}
