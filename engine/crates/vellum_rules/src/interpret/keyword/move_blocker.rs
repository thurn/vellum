//! Moving a blocking creature to block an attacking creature of your choice
//! ([`vellum_card::CombatEffect::MoveBlocker`]).
//!
//! Implements: none. Uses the combat module's blocking and trigger rules (see CR 509.1h, CR 509.3c).

use vellum_card::{Keywords, Objects, Prompt, Purpose, Types};
use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::combat;
use crate::continuous::{combat_rules, layers, rule_change};
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::{Event, Sink};
use crate::state::State;
use crate::table::GameTable;

/// [`vellum_card::CombatEffect::MoveBlocker`]: removes `blocker` from combat, makes any
/// attacking creature it was blocking that hadn't become blocked by another creature this combat
/// unblocked (see [CR 509.1h]), then has the ability's controller choose an attacking creature
/// that `blocker` could block, which it then blocks without being declared, so it "blocks" (see CR 509.3a) and the attacker becomes blocked if it was
/// unblocked (see [CR 509.3c]). That
/// may be the one it was blocking. A creature that can't block blocks nothing. Being tapped keeps a
/// creature only from being declared as a blocker (see CR 509.1a), and nothing is declared here. With `optional`
/// ([`vellum_card::CombatEffect::MayMoveBlocker`]) the controller may have it block nothing, and it
/// need not have been blocking.
///
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    optional: bool,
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
    let candidates = if s.is_current(blocker_ref)
        && s.derived(blocker_slot).types.contains(Types::CREATURE)
        && !rule_change::cant_block(s, t, blocker_slot)
    {
        s.permanents().slots().filter(|atk| {
            s.object(atk).is_attacking()
                && combat::can_block(s, t, blocker_slot, atk)
                && combat_rules::blocks_only_allows(s, t, blocker_slot, atk)
                && room_for_one_more(s, t, atk)
        })
    } else {
        Bitboard::EMPTY
    };
    if !candidates.is_empty() {
        let chooser = resolution.controller();
        let prompt = Prompt::new(Purpose::Choose).most(1);
        let chosen = if optional {
            choices::pick_or_end(game, resolution, chooser, candidates, prompt)?
        } else {
            Some(choices::pick(
                game, resolution, chooser, candidates, prompt,
            )?)
        };
        let s = &mut *game.state;
        let t = game.table;
        if let (Some(blocker), Some(attacker)) = (
            s.permanent_at(blocker_slot),
            chosen.and_then(|chosen| s.permanent_at(chosen)),
        ) && s.object(attacker.slot()).is_attacking()
        {
            combat::undeclared::block_by_effect(s, t, game.sink, blocker, attacker)?;
        }
    }
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(blocker_slot),
    ))
}

/// Whether as many creatures as block `attacker` and one more may block it: "can't be blocked by more
/// than one creature" and menace (see CR 702.111b) restrict a block that an effect makes too, with
/// the creatures blocking it now.
fn room_for_one_more<L: Layout>(s: &State<L>, t: &GameTable, attacker: L::Slot) -> bool {
    let blockers = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).blocks(attacker))
        .collect();
    let after = s.each_token(blockers).count() + 1;
    let (least, most) = combat_rules::blocker_bounds(s, t, attacker);
    let menace = s.derived(attacker).keywords.contains(Keywords::MENACE);
    let least = if menace { least.max(2) } else { least };
    (u64::from(least)..=u64::from(most)).contains(&after)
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

/// [`vellum_card::CombatEffect::RemoveFromCombatUnblocking`]: removes each of `objects` from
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
