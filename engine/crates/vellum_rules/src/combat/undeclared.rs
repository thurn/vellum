//! A creature that comes to block an attacking creature without being declared as a blocker: one put
//! onto the battlefield blocking (see [CR 509.4]), a blocking creature moved to another attacker, or
//! two that exchange what they block.
//! An effect can also make an attacking creature blocked with no blocker at all.
//!
//! [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
//!
//! Implements: none. The callers and `combat::banding` declare the rules.

use vellum_card::Objects;
use vellum_kernel::reference::Permanent;

use super::{banding, blocks};
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{BlockMade, Event, EventKind, Sink};
use crate::stack::trigger;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Keep the new assignment even when no ability listens for blocks.
pub(crate) fn note_assignment<L: Layout>(s: &State<L>, sink: &mut Sink<L>, slot: L::Slot) {
    sink.note(Event::BlocksChanged {
        blocker: s.object_ref(slot),
        attackers: s.object(slot).blocked_attackers().iter().collect(),
    });
}

/// Has `blocker` block `attacker`, and with it each other creature of its band (see
/// [CR 702.22h]). Only the abilities that trigger on an attacker becoming blocked see it (see
/// [CR 509.3c]).
///
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(crate) fn block_undeclared<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blocker: Permanent<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    block_as(s, t, sink, blocker, attacker, BlockMade::Undeclared)
}

/// [`block_undeclared`] of a creature that an effect has block, one on the battlefield already and in
/// no block now. It "blocks", though it was not declared (see [CR 509.3a]): "It will also trigger if
/// that creature becomes a blocker as the result of an effect, but only if it wasn't a blocking
/// creature at that time." What asks later which creatures blocked finds it.
///
/// [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
#[cold]
#[inline(never)]
pub(crate) fn block_by_effect<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blocker: Permanent<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    // No other creature blocks again with it.
    let block = BlockMade::Again {
        beside: blocker.slot(),
    };
    block_as(s, t, sink, blocker, attacker, block)
}

/// Has `blocker` block `attacker` as `block` says.
fn block_as<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blocker: Permanent<L>,
    attacker: Permanent<L>,
    block: BlockMade<L>,
) -> Result<(), Full> {
    let blocked_before: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_blocked())
        .collect();
    s.declare_blocker(blocker);
    s.block(blocker, attacker)?;
    if t.can(Capability::Banding) {
        banding::spread_block(s, blocker, attacker)?;
    }
    let attackers_of = |s: &State<L>| -> Bitboard<L::Slot> {
        s.object(blocker.slot())
            .blocked_attackers()
            .iter()
            .collect()
    };
    if sink.records() {
        note_assignment(s, sink, blocker.slot());
    }
    if t.can(Capability::ReadsEarlierBlocks) {
        let mut attackers = s.permanents_in(attackers_of(s));
        while let Some(attacker) = s.next_permanent(&mut attackers) {
            s.remember_block_pair(blocker, attacker)?;
        }
    }
    if t.can(Capability::ReadsBecameBlocked) {
        s.note_became_blocked()?;
    }
    if t.can(Capability::InBlockSinceUpkeep) {
        s.remember_blocked_since_upkeep()?;
    }
    // A static ability may ask which creatures are blocking.
    layers::refresh(s, t, sink)?;
    if block.blocks() {
        blocks::remember_blocker(s, t, blocker.slot())?;
        if t.listens_anywhere().hears(EventKind::Block) {
            let event = Event::Block {
                player: s.controller(blocker.slot()),
                blocker: s.object_ref(blocker.slot()),
                attacker: s.object_ref(attacker.slot()),
                block,
            };
            trigger::match_event(s, t, &event)?;
        }
    }
    if !t.listens_anywhere().hears(EventKind::Blocked) {
        return Ok(());
    }
    let mut first = block.blocks();
    let mut attackers = s.permanents_in(attackers_of(s));
    while let Some(attacker) = s.next_permanent(&mut attackers) {
        let event = Event::Blocked {
            attacker: s.object_ref(attacker.slot()),
            blocker: s.object_ref(blocker.slot()),
            first_for_attacker: !blocked_before.contains(attacker.slot()),
            first_for_blocker: std::mem::take(&mut first),
            block,
        };
        trigger::match_event(s, t, &event)?;
    }
    if t.can(Capability::WatchesCreaturesTogether) {
        let newly = attackers_of(s) & !blocked_before;
        trigger::together::match_together(s, t, EventKind::Blocked, newly)?;
    }
    Ok(())
}

/// Has `blocker` stop blocking `from` and block `to` instead, which is blocked already, and with it
/// each other creature of its band (see [CR 702.22h]). It goes on blocking the rest of the band of
/// `from`, whose blocks nothing has ended (see [CR 702.22g]). The two creatures only changed places
/// with others, so no ability triggers.
///
/// [CR 702.22g]: https://yawgatog.com/resources/magic-rules/#R70222g
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
#[cold]
#[inline(never)]
pub(crate) fn block_instead<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    blocker: Permanent<L>,
    from: Permanent<L>,
    to: Permanent<L>,
) -> Result<(), Full> {
    s.block_instead(blocker, from, to)?;
    if t.can(Capability::Banding) {
        banding::spread_block(s, blocker, to)?;
    }
    // Glyph of Delusion's ruling counts a creature that an ability switched into the block.
    if t.can(Capability::ReadsWhatBlocked) {
        for attacker in s.object(blocker.slot()).blocked_attackers().iter() {
            s.note_blocked(blocker.slot(), attacker)?;
        }
    }
    Ok(())
}

/// Has each of `blockers`, creatures that an effect has just removed from combat, block all the
/// attackers beside it, which stayed blocked creatures ([`vellum_card::CombatEffect::SwapWhatTheyBlock`]).
/// One with none blocks nothing and stays out of combat. Unlike [`block_undeclared`], the creature
/// blocks as a declared one does: abilities of "whenever this creature blocks" trigger once for it
/// (see [CR 509.3a]), and those of "becomes blocked by a creature" once for each attacker (see
/// [CR 509.3d]). Nothing becomes blocked that wasn't, so abilities of "becomes blocked" don't
/// trigger (see [CR 509.3c]). Both creatures block before anything is matched. A creature that had
/// first strike as the first combat damage step began keeps that (see CR 510.4).
///
/// [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
/// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
#[cold]
#[inline(never)]
pub(crate) fn block_again<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blockers: [(L::Slot, Bitboard<L::Slot>, bool); 2],
) -> Result<(), Full> {
    for (slot, attackers, struck_first) in blockers {
        let Some(blocker) = s.permanent_at(slot).filter(|_| !attackers.is_empty()) else {
            continue;
        };
        s.declare_blocker(blocker);
        if struck_first {
            s.mark_struck_first(blocker);
        }
        let mut attackers = s.permanents_in(attackers);
        while let Some(attacker) = s.next_permanent(&mut attackers) {
            s.block(blocker, attacker)?;
        }
        if t.can(Capability::Banding) {
            for attacker in s.object(slot).blocked_attackers().iter() {
                if let Some(attacker) = s.permanent_at(attacker) {
                    banding::spread_block(s, blocker, attacker)?;
                }
            }
        }
    }
    // A static ability may ask which creatures are blocking.
    layers::refresh(s, t, sink)?;
    for (slot, ..) in blockers {
        blocks::remember_blocker(s, t, slot)?;
    }
    let [(one, ..), (other, ..)] = blockers;
    if sink.records() {
        sink.together();
        note_assignment(s, sink, one);
        note_assignment(s, sink, other);
        sink.apart();
    }
    for (slot, beside) in [(one, other), (other, one)] {
        let block = BlockMade::Again { beside };
        let attackers: Bitboard<L::Slot> = s.object(slot).blocked_attackers().iter().collect();
        let mut left = s.permanents_in(attackers);
        let mut first = true;
        while let Some(attacker) = s.next_permanent(&mut left) {
            let (blocker, attacker) = (s.object_ref(slot), s.object_ref(attacker.slot()));
            if first && t.listens_anywhere().hears(EventKind::Block) {
                let event = Event::Block {
                    player: s.controller(slot),
                    blocker,
                    attacker,
                    block,
                };
                trigger::match_event(s, t, &event)?;
            }
            if t.listens_anywhere().hears(EventKind::Blocked) {
                let event = Event::Blocked {
                    attacker,
                    blocker,
                    first_for_attacker: false,
                    first_for_blocker: first,
                    block,
                };
                trigger::match_event(s, t, &event)?;
            }
            first = false;
        }
    }
    Ok(())
}

/// [`vellum_card::Effect::BecomeBlocked`]: each unblocked attacking creature named becomes a
/// blocked creature with no creature blocking it (see [CR 509.1h]). Abilities that trigger as it
/// becomes blocked do, but not those of "becomes blocked by a creature" (see [CR 509.3c]). The
/// event names the attacker as its own blocker to say that none blocked it. The outcome is the
/// creatures that became blocked.
///
/// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
#[cold]
#[inline(never)]
pub(crate) fn become_blocked_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let mut objects = run.scene().objects(objects);
    if run.game().table.can(Capability::Banding) {
        objects = banding::with_band_members(run.state(), objects);
    }
    let mut affected = Bitboard::EMPTY;
    for &slot in run.in_game_order(objects)?.iter() {
        let game = run.game();
        let Some(attacker) = game.state.permanent_at(slot) else {
            continue;
        };
        let object = game.state.object(slot);
        if !object.is_attacking() || object.is_blocked() {
            continue;
        }
        game.state.become_blocked(attacker);
        if game.table.can(Capability::ReadsBecameBlocked) {
            game.state.note_became_blocked()?;
        }
        if game.table.can(Capability::InBlockSinceUpkeep) {
            game.state.remember_in_block_since_upkeep(slot)?;
        }
        affected.insert(slot);
        layers::refresh(game.state, game.table, game.sink)?;
        if game.table.listens_anywhere().hears(EventKind::Blocked) {
            let attacker = game.state.object_ref(slot);
            let event = Event::Blocked {
                attacker,
                blocker: attacker,
                first_for_attacker: true,
                first_for_blocker: false,
                block: BlockMade::Undeclared,
            };
            trigger::match_event(game.state, game.table, &event)?;
        }
    }
    let game = run.game();
    if game.table.can(Capability::WatchesCreaturesTogether) {
        let kind = EventKind::Blocked;
        trigger::together::match_together(game.state, game.table, kind, affected)?;
    }
    Ok(Outcome::acted_on(run.state(), affected))
}
