//! The kinds of counter that a permanent's controller chooses for it to enter with.
//!
//! Implements: none. The parent module declares choices made as a permanent enters.

use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, Prompt, Purpose, Replaced, Rewrite};
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::choices::kind_number;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, Sink};
use crate::replacement::{Move, answer, entering_values, selected_copy};
use crate::state::{AbilityMask, CounterKind, State};
use crate::table::GameTable;

/// Has `player`, who will control the permanent in `slot`, choose `count` different kinds of
/// counter among `kinds` before it enters (see CR 614.12a), one question each, and adds one of
/// each to `entry`: keyword counters give it their keywords (see CR 122.1b). A kind already
/// picked is not offered again. Tizerus Charger escapes with one (see CR 702.138c).
#[cold]
#[inline(never)]
pub(in crate::replacement) fn chosen_counters<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: &mut Entry<L>,
    player: Seat,
    kinds: &'static [CounterKind],
    count: u8,
) -> Result<(), Full> {
    let mut picked = [false; CounterKind::ALL.len()];
    for _ in 0..count {
        let left = kinds.iter().copied().filter(|&kind| !picked[kind as usize]);
        let kind = choose_kind(s, sink, slot, player, left)?;
        picked[kind as usize] = true;
        entry.enters_with(kind, L::Count::ONE)?;
    }
    Ok(())
}

/// The kind of counter that `player` chooses among `kinds` for the permanent in `slot`.
fn choose_kind<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    kinds: impl Iterator<Item = CounterKind>,
) -> Result<CounterKind, Full> {
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    for kind in kinds {
        list.push(Opt::Number(kind_number::<L>(kind)?))?;
    }
    let prompt = Prompt::new(Purpose::AddCounterKind);
    let d =
        Decision::options(player, DecisionKind::Mode, list, prompt).about(Bitboard::single(slot));
    let Some(Opt::Number(n)) = d.candidates.option(answer(s, sink, &d)?) else {
        unreachable!("a mode is answered with one of its numbers")
    };
    Ok(CounterKind::ALL[n.to_usize()])
}

/// Applies "for each creature card exiled this way, this creature enters with a +2/+0, +1/+1, or
/// +0/+2 counter on it" ([`Rewrite::EntersWithChosenCounters`]) to `m`, a move onto the battlefield
/// whose cost to enter has been paid: the permanent's controller chooses the kind of each counter,
/// one question each, and may choose one kind again. The number is the X that the cost took, which is
/// the X of the spell that becomes the permanent (see CR 107.3m), so any other permanent asks
/// nothing.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(crate) fn with_chosen_counters<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
) -> Result<Move<L>, Full> {
    let copied = selected_copy(sink, m.slot);
    let face = entering_values(s, t, m.slot, m.entry, copied).face(t);
    let mut lost = None;
    for (n, ability) in (0u8..).zip(face.abilities) {
        let Some((Replaced::ThisEnters, Rewrite::EntersWithChosenCounters { kinds, .. })) =
            ability.replacement().map(|r| (r.replaces, r.rewrite))
        else {
            continue;
        };
        let lost = match lost {
            Some(lost) => lost,
            None => *lost.insert(layers::lost_entering(s, t, m.slot, m.entry, face, copied)?),
        };
        if lost.contains(AbilityIx::new(n)) {
            continue;
        }
        crate::coverage::hit(ability);
        let player = crate::replacement::entering_player(s, m.slot, m.entry.controller);
        for _ in 0..m.entry.x.to_u64() {
            let kind = choose_kind(s, sink, m.slot, player, kinds.iter().copied())?;
            m.entry.enters_with(kind, L::Count::ONE)?;
        }
    }
    Ok(m)
}
