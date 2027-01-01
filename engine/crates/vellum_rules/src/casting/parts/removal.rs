//! Paying a cost that removes counters of any kind from its source, as Loch Mare's "Remove two
//! counters from this creature": where the source has counters of more than one kind, its
//! player chooses the kind of each counter as they pay (see
//! [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h)): "The player pays the
//! total cost." It is asked in the step that pays a part one choice at a time
//! ([`CastStep::Objects`]), whose `left` counts the counters still to remove.
//!
//! Implements: none. Pays a part as the enclosing module does (CR 601.2h).

use super::{
    CastStep, Casting, CostAction, CostPart, Decision, Full, GameTable, Layout, Opt, Paid,
    PayingObjects, Pending, Sink, StackEntry, State, part_paid, step, top,
};
use crate::game::Game;
use crate::zones::counters::{among, any};
use vellum_card::Removed;

/// The number of counters of any kind the part at `index` of `entry`'s cost removes from its
/// source, if it is such a part.
pub(super) fn removes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    index: u8,
) -> Option<u8> {
    let Paid::Part(part) = part_paid(s, t, entry, c, index)? else {
        return None;
    };
    match part {
        CostPart::This(CostAction::RemoveCounter(None)) => Some(1),
        CostPart::This(CostAction::RemoveCounters(None, Removed::Exactly(n))) => Some(*n),
        CostPart::This(_)
        | CostPart::Chosen(..)
        | CostPart::Loyalty(_)
        | CostPart::LoyaltyX
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::ManaForEach(..)
        | CostPart::ManaForOthersInGraveyard(_)
        | CostPart::PayCounters(..)
        | CostPart::PayCountersFor(..)
        | CostPart::PayCountersX(_)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::RevealHand
        | CostPart::GetPoison(_)
        | CostPart::StickerKicker
        | CostPart::Mill(_)
        | CostPart::ExileTop(_)
        | CostPart::ExileTopOfGraveyard { .. }
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::DiscardAtRandomX
        | CostPart::RollDie(_)
        | CostPart::Behold(_)
        | CostPart::BeholdAndExile(_)
        | CostPart::BeholdMany { .. }
        | CostPart::SpendOnlyOnXColors(_)
        | CostPart::SpendOnlyOnX(_)
        | CostPart::ItsManaCost
        | CostPart::ManaCostOf(_)
        | CostPart::PaidCardManaCost
        | CostPart::GenericMana(_)
        | CostPart::Granter(_)
        | CostPart::UnattachFromSource(_)
        | CostPart::OpponentGainsLife(_)
        | CostPart::EachOtherPlayerGainsLife(_)
        | CostPart::TargetOpponentDraws(_) => None,
    }
}

/// Whether the casting `c` is paying a part that removes counters of any kind.
pub(super) fn paying<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> bool {
    matches!(c.step, CastStep::Objects(paying) if removes(s, t, entry, c, paying.part).is_some())
}

/// Starts paying the part at `index`, which removes `n` counters of any kind: it asks which
/// kind where the source has more than one, and returns false to have the part paid at once
/// ([`super::source::pay_with_source`]) where it has one kind alone.
pub(super) fn start<L: Layout>(s: &mut State<L>, mut c: Casting<L>, index: u8, n: u8) -> bool {
    let Some(source) = top(s).object() else {
        return false;
    };
    if any::only_kind(s, source.slot, None).is_some() || any::on(s, source.slot, None) == 0 {
        return false;
    }
    c.step = CastStep::Objects(PayingObjects::start(index, n));
    s.ask(Pending::Casting(c));
    true
}

/// The question of which kind of counter to remove next ([`any::question`]).
pub(super) fn decision<L: Layout>(s: &State<L>, c: &Casting<L>) -> Result<Decision<L>, Full> {
    let source = top(s).object().expect("an activated ability's source");
    Ok(any::question(s, c.player, source.slot, None, false)?
        .expect("a question asked only where the source has two kinds or more"))
}

/// Applies the answer: one counter of the kind chosen goes, then the next is asked for, or
/// where one kind is left, the rest of the part is removed from it at once. Abilities hear of
/// the whole part as one removal of each kind.
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
) -> Result<(), Full> {
    let source = top(s).object().expect("an activated ability's source");
    let mut paying = step(&c);
    let Some(kind) = any::answered(option) else {
        unreachable!("a cost's removal has no Done");
    };
    among::hold(&mut Game::new(s, t, sink), source, kind, 1, c.player)?;
    paying.left = paying.left.saturating_sub(1);
    if paying.left > 0 {
        match any::only_kind(s, source.slot, None) {
            Some(only) => {
                let n = u64::from(paying.left);
                among::hold(&mut Game::new(s, t, sink), source, only, n, c.player)?;
                paying.left = 0;
            }
            None if any::on(s, source.slot, None) > 0 => {
                c.step = CastStep::Objects(paying);
                s.ask(Pending::Casting(c));
                return Ok(());
            }
            None => paying.left = 0,
        }
    }
    among::announce(&mut Game::new(s, t, sink), c.player)?;
    super::pay(s, t, sink, c, paying.part + 1)
}
