//! The cards discarded as a permanent enters
//! ([`vellum_card::EntryAction::DiscardForCounters`]): the discard, and the keyword counters that the
//! permanent enters with for the keywords of those cards.
//!
//! Implements: none. The parent module says which rules ask for the choice.

use super::moves::apart;
use crate::bitboard::Bitboard;
use crate::card::Keywords;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::Move;
use crate::replacement::entering::copied_counters;
use crate::replacement::event::{EventKind, Reason, Sink};
use crate::state::{CounterKind, State, Zone};
use crate::table::GameTable;

/// Has `player` discard `cards` together as the object of `m` enters, and adds to what it enters with
/// `per` counters of each of `kinds` whose keyword one of the cards has (see CR 122.1b).
pub(super) fn for_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: &mut Move<L>,
    (player, cards): (Seat, Bitboard<L::Slot>),
    (kinds, per): (&[CounterKind], u8),
) -> Result<(), Full> {
    let outer = sink.revealed_discards.replace(Vec::new());
    let discarded = apart(s, t, sink, m.slot, |game| {
        crate::actions::discard::caused_by(game, player, |game| {
            crate::zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Discard)
        })?;
        if t.listens_anywhere().hears(EventKind::DiscardBatch) {
            let by = Some(player);
            crate::stack::trigger::discard_batch(game.state, t, player, by, cards)?;
        }
        Ok(())
    });
    let revealed = std::mem::replace(&mut sink.revealed_discards, outer);
    discarded?;
    let found = keywords(s, t, cards, revealed.unwrap_or_default().iter());
    for &kind in kinds {
        if found.contains(kind.keywords()) {
            let n = L::Count::from(per);
            copied_counters::add(sink, m.slot, &mut m.entry, kind, n)?;
        }
    }
    Ok(())
}

/// The keywords of the discarded `cards`, each read where the discard put it: a card that has lost its
/// abilities there has none. See [CR 701.9c]: "If a card is discarded, but an effect causes it to be
/// put into a hidden zone instead of into its owner's graveyard without being revealed, all values of
/// that card's characteristics are considered to be undefined." So one in a hidden zone is read only
/// if it is in `revealed`, with what it had as it was revealed. A "hexproof from [quality]" ability
/// is a hexproof ability (see CR 702.11d).
///
/// [CR 701.9c]: https://yawgatog.com/resources/magic-rules/#R7019c
fn keywords<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    cards: Bitboard<L::Slot>,
    revealed: impl Iterator<Item = &'a (Seat, vellum_kernel::query::Copiable<L>)>,
) -> Keywords {
    let mut found = Keywords::NONE;
    let public = cards & !(s.in_zone(Zone::Library) | s.in_zone(Zone::Hand));
    for card in s.unstacked(public).sorted(|card| card) {
        found = found.union(s.keywords(t, card));
    }
    for (_, card) in revealed {
        found = found.union(card.keywords(t));
    }
    if found.hexproof_from_quality() {
        found = found.union(Keywords::HEXPROOF);
    }
    found
}
