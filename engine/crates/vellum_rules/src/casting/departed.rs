//! A spell being cast, or an ability being activated or put on the stack, when a player other
//! than its controller leaves the game (see [CR 800.4a]): their objects are gone, so a target
//! already chosen, one still to choose or part of the cost may be gone with them.
//!
//! The question that is open stays open while everything the casting needs is still there.
//! Otherwise the casting is taken back ([CR 601.2]): "If a player is unable to comply with the
//! requirements of a step listed below while performing that step, the casting of the spell is
//! illegal; the game returns to the moment before the casting of that spell was proposed". The
//! state keeps a copy of that moment only for a spell with assist, until its payment begins, and for
//! a spell or activation whose cost a target drawn at random may change
//! ([`State::keep_before_cast`]). For any other the card goes back to where it was cast from, and
//! a cost already paid stays paid. A session takes back a cast in progress before a player
//! concedes, from the copy it keeps, so few castings of a person come here.
//!
//! Implements: none. The casting module declares the rules of casting spells.
//!
//! [CR 601.2]: https://yawgatog.com/resources/magic-rules/#R6012
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a

use vellum_kernel::reference::Spell;

use super::costs::cast_payable;
use super::steps::{target_spec, top};
use super::targets::{Itself, paid, restricted, target_options, target_trigger};
use crate::decision::Decision;
use crate::fixed::Full;
use crate::layout::{Layout, Queue, UnsignedNumber as _};
use crate::replacement::event::{self, Event, Reason, Sink};
use crate::state::{
    AbilityTarget, CastKind, CastStep, Casting, Pending, StackEntry, State, Target, Zone,
};
use crate::table::{Capability, GameTable};

/// Keeps the open question of `c`, or takes the casting back, once another player has left.
/// `before` is the question as it was before they left, and `kept` says that everything the
/// caster controlled is still there.
pub(crate) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    before: Option<&Decision<L>>,
    kept: bool,
) -> Result<(), Full> {
    if super::assist::is_pending(c)
        && s.players().contains(top(s).controller())
        && top(s).targets.iter().all(|&target| remains(s, target))
    {
        return super::assist::settle_departed(s, t, sink, c, before);
    }
    // The opponent who was choosing a target has left: the caster names another (see CR 800.4g).
    if let CastStep::OpponentTarget(chooser) = c.step
        && !s.players().contains(chooser)
        && s.players().contains(c.player)
    {
        let again = Casting {
            step: CastStep::TargetCount,
            ..*c
        };
        if super::targets::chooser::any(s, t, &again) {
            s.settle_question();
            return super::steps::advance(s, t, sink, again);
        }
        return take_back(s, t, sink, c);
    }
    // So does the caster where the opponent who was choosing the mode has left.
    if let CastStep::OpponentMode(chooser) = c.step
        && !s.players().contains(chooser)
        && s.players().contains(c.player)
        && !s.opponents_of(c.player).is_empty()
    {
        let again = Casting {
            step: CastStep::Modes(vellum_card::ModePicks::default()),
            ..*c
        };
        s.settle_question();
        return super::steps::advance(s, t, sink, again);
    }
    let mut updated = *c;
    if refresh_question(s, t, sink, &mut updated, before, kept)? {
        if updated.step != c.step {
            s.ask(Pending::Casting(updated));
        }
        return Ok(());
    }
    take_back(s, t, sink, c)
}

/// Updates the open question and checks whether `c` can still be completed from it.
fn refresh_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
    before: Option<&Decision<L>>,
    kept: bool,
) -> Result<bool, Full> {
    // A player who was choosing another player's targets has left: another one chooses anew (see
    // CR 800.4g).
    if !s.players().contains(c.player) {
        return Ok(false);
    }
    let entry = top(s);
    if !entry.targets.iter().all(|&target| remains(s, target)) {
        return Ok(false);
    }
    match c.step {
        CastStep::X
        | CastStep::Phyrexian
        | CastStep::ColorForLife
        | CastStep::LifeForLess { .. }
        | CastStep::TargetCount
        | CastStep::Target { .. }
        | CastStep::Modes(_)
        | CastStep::Divide { .. }
        | CastStep::DivideTotal { .. }
        | CastStep::Replicate { .. }
        | CastStep::PayMoreForCounters { .. }
        | CastStep::Repeated { .. }
        | CastStep::GrantedReplicate { .. }
        | CastStep::GrantedReplicateLife
        | CastStep::Splice
        | CastStep::GraveyardType
        | CastStep::Offer
        | CastStep::TargetType
        | CastStep::TargetChooser
        | CastStep::OpponentTarget(_)
        | CastStep::ModeChooser
        | CastStep::OpponentMode(_)
        | CastStep::Reduced
        | CastStep::SpendAnyType
        | CastStep::CostChoice
        | CastStep::Gift => {
            if !(c.triggered() || cast_payable(s, t)) || !choices_left(s, t, entry, c) {
                return Ok(false);
            }
            // The departing player may take a mana source or a cost reduction with them.
            if matches!(c.step, CastStep::Replicate { .. }) {
                let most = super::replicate::max_replicates(s, t, c)?;
                c.step = CastStep::Replicate { most };
            }
            if let CastStep::Repeated { index, .. } = c.step {
                let most = super::repeated::most(s, t, c, index)?;
                c.step = CastStep::Repeated { most, index };
            }
            Ok(!super::decision(s, t, sink, c)?.is_empty())
        }
        // Part of the cost may be paid, so what is left of it is not checked against what its
        // player has: the payment goes on only if it asks the same question as before.
        // The caster has left, or a target has ([`super::assist::settle_departed`] has the rest).
        CastStep::AssistHelper | CastStep::AssistPay(_) => Ok(false),
        CastStep::Plan
        | CastStep::PlanAfterMana { .. }
        | CastStep::Manual { .. }
        | CastStep::Objects(_)
        | CastStep::ArrangeBottom { .. } => {
            Ok(kept && before == Some(&super::decision(s, t, sink, c)?))
        }
        CastStep::Outlet { slot, ability, .. } => Ok(kept
            && crate::mana::keeps_own_ability(s, t, slot, ability)
            && before == Some(&super::decision(s, t, sink, c)?)),
    }
}

/// Whether a target already chosen is still in the game.
fn remains<L: Layout>(s: &State<L>, target: Target<L>) -> bool {
    if let Some(object) = target.as_object() {
        return s.is_current(object);
    }
    if let Some(player) = target.as_player() {
        return s.players().contains(player);
    }
    matches!(target.as_ability(), Some(AbilityTarget::At(_)))
}

/// Whether the modes and targets still to choose can all be chosen. A modal spell or ability
/// that has begun choosing its modes, or that has a step before them, is taken back instead of
/// checked: which modes are legal was settled as it was offered.
fn choices_left<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> bool {
    if let CastStep::Modes(picks) = c.step {
        return picks.is_empty();
    }
    // An opponent has yet to choose the one mode, or to be named for it.
    if matches!(c.step, CastStep::ModeChooser | CastStep::OpponentMode(_)) {
        return true;
    }
    // A spell that chooses "up to" a number of modes, or modes within a budget of pawprints, may
    // have chosen none (see CR 700.2i).
    let must_choose = (entry.ability_in(t))
        .and_then(vellum_card::Ability::modes)
        .is_some_and(|modal| modal.choose.min != 0);
    if must_choose && s.entry_modes(entry).is_empty() {
        return false;
    }
    let mut ahead = *c;
    while let Some(spec) = target_spec(s, t, entry, ahead.spec) {
        let needed = if let CastStep::Target { left } = ahead.step {
            left
        } else if spec.optional || !paid::applies(s, t, spec, || Itself::top(entry)) {
            0
        } else {
            restricted::fixed(s, spec, entry.controller(), entry.x.to_u8_saturating())
        };
        if needed > 0 {
            let options = target_options(s, t, &ahead);
            // One target of each player's: the player who left takes one of those still needed
            // with them, however many permanents the others control.
            // "For each opponent" requires nothing of one who has nothing to target, and "for each
            // graveyard" nothing of one with no legal card. One already
            // being chosen counted those who had something, so a player who left may have taken
            // one of them.
            if spec.one_each_that_has() {
                if matches!(ahead.step, CastStep::Target { .. })
                    && restricted::most(s, spec, options) < u64::from(needed)
                {
                    return false;
                }
                ahead.spec = ahead.spec.next();
                ahead.step = CastStep::TargetCount;
                continue;
            }
            let most = if spec.per == vellum_card::PerPlayer::No {
                options.count(s)
            } else {
                restricted::most(s, spec, options)
            };
            if most < u64::from(needed) {
                return false;
            }
        }
        ahead.spec = ahead.spec.next();
        ahead.step = CastStep::TargetCount;
    }
    true
}

/// Takes `c` back. A triggered ability is put on the stack again from its start, which chooses
/// its modes and targets anew or, with none legal, removes it (see CR 603.3d).
pub(super) fn take_back<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<(), Full> {
    let place = s.stack().len() - 1;
    match c.kind {
        CastKind::Spell(_) => {
            let spell = top(s).spell().and_then(|spell| s.spell(spell));
            let spell = spell.expect("the spell being cast");
            if s.may_undo_cast() {
                return restore(s, t, sink, spell);
            }
            s.undo_cast_raised(t);
            // What was chosen to reduce its cost stays on the battlefield, no longer chosen.
            if t.can(Capability::UsesPermanentToCast) {
                s.forget_reduced(spell.into());
            }
            super::unstack(s, t, sink, spell, c.from)?;
            event::move_one(s, t, sink, spell.slot(), c.from, Reason::Effect)?;
            s.settle_question();
        }
        CastKind::Activation => {
            s.take_ability_off_stack(sink, place)?;
            if !s.undo_cast() {
                s.undo_cast_raised(t);
                s.settle_question();
            }
        }
        CastKind::Trigger => {
            s.undo_cast_raised(t);
            let entry = s.take_ability_off_stack(sink, place)?;
            let entry = entry.expect("the triggered ability being put on the stack");
            s.settle_question();
            let again = StackEntry {
                x: entry.x,
                batch: entry.batch,
                ..StackEntry::new(entry.item)
            };
            s.put_on_stack_with_words(sink, again, Some(entry.words))?;
            target_trigger(s, t, sink)?;
        }
    }
    Ok(())
}

/// Takes back the cast of `spell` by making the game what it was before the cast, which the state
/// kept. The events say that the card goes back to where it was, with no replacement effect and no
/// trigger (see [CR 734.1]): "No abilities trigger and no effects apply as a result of an undone action."
///
/// [CR 734.1]: https://yawgatog.com/resources/magic-rules/#R7341
#[cold]
#[inline(never)]
fn restore<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    spell: Spell<L>,
) -> Result<(), Full> {
    let slot = spell.slot();
    s.take_off_stack(t, sink, spell)?;
    s.undo_cast();
    let to = s.object(slot).zone();
    sink.push(Event::ZoneChange {
        object: s.object_ref(slot),
        from: Zone::Stack,
        to,
        reason: Reason::Effect,
        library_top: (to == Zone::Library).then_some(true),
        multiplicity: Default::default(),
    });
    Ok(())
}
