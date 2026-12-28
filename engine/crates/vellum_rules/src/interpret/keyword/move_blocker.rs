//! Moving a blocking creature to block an attacking creature of your choice
//! ([`vellum_card::KeywordEffect::MoveBlocker`]).
//!
//! Implements: none. Uses the combat module's blocking and trigger rules (see CR 509.1h, CR 509.3c).

use vellum_card::{Objects, Prompt, Purpose, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::combat;
use crate::continuous::layers;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::{Event, EventKind};
use crate::stack::trigger;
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
    let was_blocking = s.object(blocker_slot).blocked_attackers();
    s.remove_from_combat(blocker);
    for atk_slot in was_blocking.iter() {
        if s.object(atk_slot).is_attacking()
            && !s.was_blocked_by_other_this_combat(atk_slot, blocker_ref)
            && let Some(atk) = s.permanent_at(atk_slot)
        {
            s.become_unblocked(atk);
        }
    }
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
            let first_for_attacker = !s.object(chosen).is_blocked();
            s.declare_blocker(blocker);
            s.block(blocker, attacker)?;
            if t.can(Capability::ReadsEarlierBlocks) {
                s.remember_block_pair(blocker, attacker)?;
            }
            layers::refresh(s, t, game.sink)?;
            if t.listens_anywhere().hears(EventKind::Blocked) {
                let event = Event::Blocked {
                    attacker: s.object_ref(chosen),
                    blocker: s.object_ref(blocker_slot),
                    first_for_attacker,
                    first_for_blocker: false,
                    declared: false,
                };
                trigger::match_event(s, t, &event)?;
            }
        }
    }
    Ok(Outcome::acted_on(
        run.state(),
        Bitboard::single(blocker_slot),
    ))
}
