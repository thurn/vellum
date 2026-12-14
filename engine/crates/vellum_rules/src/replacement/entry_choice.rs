//! Choices of an additional counter a permanent's own replacement asks as the permanent enters
//! ([`Rewrite::MayAddCounter`]): riot ([CR 702.136a]): "“Riot” means “You may have this
//! permanent enter with an additional +1/+1 counter on it. If you don't, it gains haste.”" and
//! unleash's first ability ([CR 702.98a]): "“Unleash” means “You may have this permanent enter
//! with an additional +1/+1 counter on it” and “This permanent can't block as long as it has a
//! +1/+1 counter on it.”"
//!
//! The replacement modifies how the permanent enters, so its choice is made before it enters
//! (see [CR 614.12a]): "If a replacement effect that modifies how a permanent enters the
//! battlefield requires a choice, that choice is made before the permanent enters the
//! battlefield." It is asked once the move's other replacements have applied, as devour's is
//! ([`super::devouring`]). The keywords given when the counter is declined are a continuous
//! effect on the permanent that starts as it arrives ([`gain_otherwise`]) and lasts for as long
//! as it stays on the battlefield, whoever controls it.
//!
//! Implements: CR 702.136, CR 702.98a
//!
//! [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
//! [CR 702.98a]: https://yawgatog.com/resources/magic-rules/#R70298a
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a

use super::{Move, answer, entering_values, selected_copy};
use crate::bitboard::Bitboard;
use crate::card::{AbilityIx, Keywords, Prompt, Purpose, Replaced, Rewrite};
use crate::continuous::layers;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{AbilityMask, CounterKind, State};
use crate::table::GameTable;
use vellum_kernel::Number as _;

/// The counter kind and the keywords given otherwise of the "may enter with an additional
/// counter" replacement of the object in `slot`, entering as `m` says with the copy it chose,
/// if it has one it would keep on the battlefield ([`layers::lost_entering`], see CR 614.12).
/// A permanent that enters as a copy of something else has the copied face's abilities only.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
fn may_add_counter_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &Sink<L>,
    m: &Move<L>,
) -> Result<Option<(CounterKind, Keywords)>, Full> {
    let copied = selected_copy(sink, m.slot);
    let face = entering_values(s, t, m.slot, m.entry, copied).face(t);
    let Some((n, kind, otherwise, ability)) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::MayAddCounter { kind, otherwise }) => {
                Some((n, kind, otherwise, a))
            }
            _ => None,
        }
    }) else {
        return Ok(None);
    };
    if layers::lost_entering(s, t, m.slot, m.entry, face, copied)?.contains(AbilityIx::new(n)) {
        return Ok(None);
    }
    crate::coverage::hit(ability);
    Ok(Some((kind, otherwise)))
}

/// The question whether the permanent in `slot` enters with an additional counter of `kind`,
/// asked of `player`: [`Purpose::EntryCounter`], about the entering permanent, with the
/// counter kind's index in [`CounterKind::ALL`] as its `most`.
fn question<L: Layout>(
    player: crate::ids::Seat,
    slot: L::Slot,
    kind: CounterKind,
) -> Result<Decision<L>, Full> {
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let index = CounterKind::ALL
        .iter()
        .position(|&k| k == kind)
        .unwrap_or(0);
    let prompt = Prompt::new(Purpose::EntryCounter).most(u16::try_from(index).unwrap_or(0));
    Ok(Decision::options(player, DecisionKind::YesNo, list, prompt).about(Bitboard::single(slot)))
}

/// Applies a [`Rewrite::MayAddCounter`] replacement to `m`, a move onto the battlefield whose
/// other replacements have applied. Its controller answers [`question`] through the record of
/// answers ([`answer`]). On a yes, the counter meets the replacement effects of counters as the
/// permanent's other entering counters do, and joins any it already enters with of that kind.
/// On a no, the permanent arrives with the keywords the replacement gives otherwise, haste for
/// riot (CR 702.136a: "If you don't, it gains haste."). Out of line: only a game with a card
/// that chooses as it enters comes here.
#[cold]
#[inline(never)]
pub(crate) fn adding_counter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut m: Move<L>,
) -> Result<Move<L>, Full> {
    let Some((kind, otherwise)) = may_add_counter_of(s, t, sink, &m)? else {
        return Ok(m);
    };
    let player = super::entering_player(s, m.slot, m.entry.controller);
    let d = question(player, m.slot, kind)?;
    if d.candidates.option(answer(s, sink, &d)?) != Some(Opt::Yes) {
        if !otherwise.is_empty() {
            m.entry.otherwise = super::event::Otherwise::Gains;
        }
        return Ok(m);
    }
    let entering = super::Entering {
        entry: m.entry,
        copied: selected_copy(sink, m.slot),
        controller: player,
    };
    let proposal = super::Counters {
        on: m.slot,
        kind,
        amount: L::Count::ONE,
        by_effect: true,
    };
    let count = super::entering_counters(s, t, sink, proposal, entering)?;
    m.entry.counters = Some(match m.entry.counters {
        Some((had, n)) if had == kind => (kind, n.checked_add(count).ok_or(Full::here())?),
        _ => (kind, count),
    });
    Ok(m)
}

/// Has the permanent that just arrived, whose controller declined its additional counter, gain
/// the keywords its replacement gives otherwise for as long as it stays on the battlefield: an
/// effect of its own card that a change of control does not end. Riot's haste (see CR 702.136a)
/// lasts indefinitely, as Burning-Tree Vandal's rulings say. Out of line: only a permanent
/// that declined riot's counter comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent entered with, before any copy effect starts"
)]
pub(crate) fn gain_otherwise<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: vellum_kernel::reference::Permanent<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let (card, face) = s.definition(slot).record(t);
    let keywords = t
        .def(card)
        .face(face)
        .abilities
        .iter()
        .filter_map(|a| {
            if let Rewrite::MayAddCounter { otherwise, .. } = a.replacement()?.rewrite {
                Some(otherwise)
            } else {
                None
            }
        })
        .fold(Keywords::NONE, Keywords::union);
    if keywords.is_empty() {
        return Ok(());
    }
    let one = s.permanents_in(Bitboard::single(slot));
    s.start_effect_on_set(
        card,
        one,
        &[vellum_kernel::effects::LayerChange::AddKeywords(keywords)],
        vellum_kernel::store::Duration::Indefinite,
    )
}
