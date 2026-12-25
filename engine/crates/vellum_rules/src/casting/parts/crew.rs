//! Paying a part measured in total power: crew's and saddle's taps, and the creatures a player
//! taps past the power asked.
//!
//! Implements: none. Pays one creature toward the cost its parent module asks for.

use super::decision::{choices, pay_with};
use super::{CastStep, Casting, OPTIONS, Opt, Pending, pay, step, top};
use crate::bitboard::Bitboard;
use crate::card::CostAction;
use crate::continuous::rule_change::crew_power;
use crate::decision::{Candidates, DecisionKind};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::layout::Queue as _;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Taps one creature for a part measured in total power, as crewing or saddling does, and
/// returns the power still needed. The creature counts as [`crew_power`] says. See CR 702.122b: "A creature 'crews a Vehicle' when it's
/// tapped to pay the cost to activate a Vehicle's crew ability." The power left floors at 0
/// once met.
pub(super) fn pay_with_power<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    slot: L::Slot,
    left: u8,
) -> Result<u8, Full> {
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let power = crew_power(s, t, slot);
    pay_with(s, t, sink, action, slot)?;
    crate::stack::trigger::tapped_for_mount(s, t, slot)?;
    Ok(left - u8::try_from(power.min(u64::from(left))).expect("bounded by the remaining cost"))
}

/// Whether a player who has tapped enough power may tap more creatures for the same crew or saddle
/// cost. The rules always allow it (see [CR 702.122a]): "Tap any number of other untapped
/// creatures you control with total power N or greater". It changes something only where a card
/// asks which creatures crewed or saddled a permanent, how many or of what kind, so the player is asked only in
/// a game with such a card.
///
/// [CR 702.122a]: https://yawgatog.com/resources/magic-rules/#R702122a
#[inline]
pub fn may_tap_more(t: &GameTable) -> bool {
    t.can_any([
        Capability::ReadsCrewedBy,
        Capability::ReadsCrewerKinds,
        Capability::ReadsMountedBy,
    ])
}

/// Applies an answer to a crew or saddle cost: the creature `picked` is tapped for it, and with
/// none the player taps no more. Once the power is met the cost is paid, unless the player may
/// tap another creature too ([`may_tap_more`]).
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    action: CostAction,
    picked: Option<L::Slot>,
) -> Result<(), Full> {
    let mut paying = step(&c);
    if let Some(slot) = picked {
        paying.left = pay_with_power(s, t, sink, action, slot, paying.left)?;
        c.step = CastStep::Objects(paying);
        if paying.left > 0 || (may_tap_more(t) && !choices(s, t, top(s), &c)?.is_empty()) {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
    }
    pay(s, t, sink, c, paying.part + 1)
}

/// The question of a crew or saddle cost, with `able` the creatures the player may tap: which
/// creature, while power is still to pay, and then which one more or none. The end comes first, so
/// that a player who takes the first answer taps no more than they must.
pub(super) fn question<L: Layout>(
    able: Bitboard<L::Slot>,
    left: u8,
) -> Result<(DecisionKind, Candidates<L>), Full> {
    if left > 0 {
        return Ok((DecisionKind::ChooseObject, Candidates::Objects(able)));
    }
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    options.push(Opt::Done)?;
    Candidates::<L>::extend_options(&mut options, able, |out, slot| out.push(Opt::Object(slot)))?;
    Ok((DecisionKind::ChooseUpTo, Candidates::Options(options)))
}
