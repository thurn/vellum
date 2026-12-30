//! Moving a blocking creature to block an attacking creature of your choice
//! ([`vellum_card::KeywordEffect::MoveBlocker`]).
//!
//! Implements: none. Uses the combat module's blocking and trigger rules (see CR 509.1h, CR 509.3c).

use vellum_card::{Objects, Prompt, Purpose, Types};
use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::combat;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::{Event, Sink};
use crate::state::State;
use crate::table::Capability;

/// [`vellum_card::KeywordEffect::MoveBlocker`]: removes `blocker` from combat, makes any
/// attacking creature it was blocking that hadn't become blocked by another creature this combat
/// unblocked (see [CR 509.1h]), then has the ability's controller choose an attacking creature
/// that `blocker` could block, which it then blocks without being declared (see [CR 509.3c]).
///
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let mut named = run.permanents(objects);
    let Some(blocker) = run.state().next_permanent(&mut named) else {
        return Ok(Outcome::NOTHING);
    };
    let blocker_slot = blocker.slot();
    let (game, resolution) = run.resolving();
    let s = &mut *game.state;
    let t = game.table;
    let blocker_ref = s.object_ref(blocker_slot);
    unblock(s, game.sink, blocker);
    layers::refresh(s, t, game.sink)?;
    let candidates =
        if s.is_current(blocker_ref) && s.derived(blocker_slot).types.contains(Types::CREATURE) {
            s.permanents().slots().filter(|atk| {
                s.object(atk).is_attacking() && combat::can_block(s, t, blocker_slot, atk)
            })
        } else {
            Bitboard::EMPTY
        };
    if !candidates.is_empty() {
        let chooser = resolution.controller();
        let prompt = Prompt::new(Purpose::Choose).most(1);
        let chosen = choices::pick(game, resolution, chooser, candidates, prompt)?;
        let s = &mut *game.state;
        let t = game.table;
        if let (Some(blocker), Some(attacker)) =
            (s.permanent_at(blocker_slot), s.permanent_at(chosen))
            && s.object(chosen).is_attacking()
        {
            combat::block_undeclared(s, t, game.sink, blocker, attacker)?;
            if t.can(Capability::ReadsBlocksThisTurn) {
                for attacker in s.object(blocker_slot).blocked_attackers().iter() {
                    s.remember_block_this_turn(blocker_slot, attacker)?;
                }
            }
            if t.can(Capability::ReadsWhatBlocked) {
                for attacker in s.object(blocker_slot).blocked_attackers().iter() {
                    s.note_blocked(blocker_slot, attacker)?;
                }
            }
        }
    }
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(blocker_slot),
    ))
}

/// Removes `blocker` from combat and makes each attacking creature it was blocking that no other
/// creature blocked this combat unblocked (see [CR 509.1h]).
///
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
fn unblock<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>, blocker: Permanent<L>) {
    let blocker_slot = blocker.slot();
    let blocker_ref = s.object_ref(blocker_slot);
    let was_blocking = s.object(blocker_slot).blocked_attackers();
    s.remove_from_combat(blocker);
    if sink.records() {
        sink.together();
        sink.note(Event::BlocksChanged {
            blocker: blocker_ref,
            attackers: Bitboard::EMPTY,
        });
    }
    for atk_slot in was_blocking.iter() {
        if s.object(atk_slot).is_attacking()
            && !s.was_blocked_by_other_this_combat(atk_slot, blocker_ref)
            && let Some(atk) = s.permanent_at(atk_slot)
        {
            s.become_unblocked(atk);
            if sink.records() {
                sink.note(Event::Unblocked {
                    attacker: s.object_ref(atk_slot),
                });
            }
        }
    }
    if sink.records() {
        sink.apart();
    }
}

/// [`vellum_card::KeywordEffect::RemoveFromCombatUnblocking`]: removes each of `objects` from
/// combat and unblocks what it alone had blocked. The outcome is those removed.
#[cold]
#[inline(never)]
pub(super) fn remove_unblocking<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let mut left = run.permanents(objects);
    let mut removed = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        removed.insert(permanent.slot());
        let game = run.game();
        unblock(game.state, game.sink, permanent);
    }
    let game = run.game();
    layers::refresh(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(run.state(), removed))
}
