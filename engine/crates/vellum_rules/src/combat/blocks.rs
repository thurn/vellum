//! The events of a complete declaration of blockers: the pairs the trigger matcher reads and
//! the pairs the sink records.
//!
//! Implements: none. The combat module declares the rules of declaring blockers.

use super::{attack_parts, banding, block_cost, block_team, defenders};
use crate::PlayerSet;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{BlockMade, Event, EventKind, Sink};
use crate::stack::trigger;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_card::Words;
use vellum_kernel::bitboard::Bitboard;
use vellum_kernel::filter::Evaluate as _;
use vellum_kernel::memos::Met;

pub(crate) mod random_piles;

/// Finishes the block declaration, and says what was declared: each blocker and the creature it
/// blocks, in the order the blockers entered the battlefield, as one group ([CR 509.1]: "First, the
/// defending player declares blockers. This turn-based action doesn't use the stack."). Once
/// the declaration is complete ([CR 509.1i]), "Any abilities that trigger on blockers being
/// declared trigger." Only games with a listener for blocks look for those triggers.
///
/// With more than one defending player, each declares in turn (see CR 802.4): finishing one
/// player's declaration opens the next one's, and only the last finishes the declaration. Teammates
/// who take their turns together make one declaration ([`block_team`]).
///
/// Any cost to block is paid first ([`block_cost`]), before the next defending player declares
/// (see [CR 509.1d]).
///
/// When [`Capability::CombatRequirements`] is set, banding spreads declared blocks to other band
/// members here (see [CR 702.22h]), after the declaration has been checked against requirements
/// and restrictions ([CR 509.1b], [CR 509.1c]).
///
/// [CR 509.1]: https://yawgatog.com/resources/magic-rules/#R5091
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
/// [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
/// [CR 509.1i]: https://yawgatog.com/resources/magic-rules/#R5091i
/// [CR 702.22h]: https://yawgatog.com/resources/magic-rules/#R70222h
pub fn finish_blocks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let done = defenders::done(s);
    if s.shares_turns() {
        return block_team::finish(s, t, sink, done);
    }
    if t.can(Capability::CombatRequirements) && !block_cost::pay_or_ask(s, t, sink, done)? {
        return Ok(());
    }
    attack_parts::blocks::pay_then_next(s, t, sink, done)
}

/// The rest of [`finish_blocks`], once the player whose declaration ended has paid for it, those
/// in `done` having declared before: the next player's declaration, if any is left.
pub(super) fn next_declaration<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    s.settle_question();
    if s.shares_turns() {
        return block_team::paid(s, t, sink, done);
    }
    if s.defending_players().count() > 1 && defenders::ask_next(s, t, done) {
        return Ok(());
    }
    blocks_declared(s, t, sink)
}

/// The end of [`finish_blocks`], once no defending player is left to declare.
#[inline]
pub(super) fn blocks_declared<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    s.settle_question();
    // A static ability of "unblocked attacking creatures" applies before anything triggers.
    s.unblocked_changed();
    layers::refresh(s, t, sink)?;
    if t.can(Capability::BlockDeclarationRules) {
        block_declaration_rules(s, t, sink)?;
    }
    if sink.records() {
        note_blocks(s, sink);
    }
    Ok(())
}

/// Runs the optional steps after the declaration, spreading blocks before matching triggers.
#[cold]
#[inline(never)]
fn block_declaration_rules<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if t.can(Capability::Banding) && t.can(Capability::CombatRequirements) {
        banding::spread_blocks(s)?;
        layers::refresh(s, t, sink)?;
    }
    if !t.tallies().met().is_empty() {
        note_block_kinds(s, t)?;
    }
    if t.can(Capability::ReadsEarlierBlocks) {
        s.remember_block_pairs()?;
    }
    if t.can(Capability::ReadsBlocksThisTurn) {
        s.remember_blocks_this_turn()?;
    }
    if t.can(Capability::ReadsWhatBlocked) {
        s.note_blocks_this_turn()?;
    }
    if t.can(Capability::ReadsBecameBlocked) {
        s.note_became_blocked()?;
    }
    if t.can(Capability::InBlockSinceUpkeep) {
        s.remember_blocked_since_upkeep()?;
    }
    if t.can(Capability::ReadsBlockedThisTurn)
        || t.can(Capability::CombatDeclarations)
        || t.can(Capability::AttackedOrBlockedSinceUpkeep)
        || t.can(Capability::InBlockSinceUpkeep)
    {
        note_blockers(s, t)?;
    }
    if t.listens_anywhere().hears(EventKind::Block) {
        match_blocks(s, t)?;
    }
    if t.listens_anywhere().hears(EventKind::Blocked) {
        raise_blocked_pairs(s, t)?;
    }
    Ok(())
}

/// Has each declared blocker remember for the turn that it blocked
/// ([`vellum_card::Filter::BlockedThisTurn`]).
#[cold]
#[inline(never)]
fn note_blockers<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if s.object(slot).is_blocking() {
            note_blocker(s, t, slot)?;
        }
    }
    Ok(())
}

/// [`note_blockers`] of the one creature in `slot`.
fn note_blocker<L: Layout>(s: &mut State<L>, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
    if t.can(Capability::ReadsBlockedThisTurn) {
        s.remember_blocked(slot)?;
    }
    if t.can(Capability::CombatDeclarations) {
        s.remember_declaration(slot)?;
    }
    if t.can(Capability::AttackedOrBlockedSinceUpkeep) {
        s.remember_attacked_or_blocked_since_upkeep(slot)?;
    }
    if t.can(Capability::InBlockSinceUpkeep) {
        s.remember_in_block_since_upkeep(slot)?;
    }
    Ok(())
}

/// Has the game remember that the creature in `blocker` blocks what it blocks now, as
/// [`block_declaration_rules`] does of a whole declaration: an effect had it block again
/// ([`super::undeclared::block_again`]).
pub(super) fn remember_blocker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    blocker: L::Slot,
) -> Result<(), Full> {
    let attackers = s.object(blocker).blocked_attackers();
    if attackers.is_empty() {
        return Ok(());
    }
    if !t.tallies().met().is_empty() {
        note_block_kinds_of(s, t, blocker)?;
    }
    for attacker in attackers.iter() {
        if t.can(Capability::ReadsEarlierBlocks)
            && let (Some(by), Some(attacker)) = (s.permanent_at(blocker), s.permanent_at(attacker))
        {
            s.remember_block_pair(by, attacker)?;
        }
        if t.can(Capability::ReadsBlocksThisTurn) {
            s.remember_block_this_turn(blocker, attacker)?;
        }
        if t.can(Capability::ReadsWhatBlocked) {
            s.note_blocked(blocker, attacker)?;
        }
    }
    note_blocker(s, t, blocker)
}

/// Has each creature in a declared block remember which of the kinds of creature a card asks about
/// the other one was ([`vellum_card::Filter::BlockedOrBlockedByMatchingThisTurn`]), once banding
/// has spread the blocks. What a creature is counts as the blocks are declared: it may leave or
/// change afterward.
#[cold]
#[inline(never)]
fn note_block_kinds<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        note_block_kinds_of(s, t, s.battlefield()[i])?;
    }
    Ok(())
}

/// [`note_block_kinds`] of the blocks of the one creature in `blocker`.
fn note_block_kinds_of<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    blocker: L::Slot,
) -> Result<(), Full> {
    for attacker in s.object(blocker).blocked_attackers().iter() {
        for (slot, other) in [(blocker, attacker), (attacker, blocker)] {
            s.note_met(t, slot, &|s, met, you| {
                matches!(met, Met::Blocked(filter)
                    if filter.matches(s, t, other, you, &Words::NONE))
            })?;
        }
    }
    Ok(())
}

/// Sends one pair per blocking creature to the trigger matcher. Per [CR 509.3a], a
/// "blocks" ability "generally triggers only once each combat for that creature, even
/// if it blocks multiple creatures." The sink still records every declared pair.
///
/// [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
#[cold]
#[inline(never)]
pub(super) fn match_blocks<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if let Some(attacker) = s.object(slot).blocked_attackers().iter().next() {
            let event = Event::Block {
                player: s.controller(slot),
                blocker: s.object_ref(slot),
                attacker: s.object_ref(attacker),
                block: BlockMade::Declared,
            };
            trigger::match_event(s, t, &event)?;
        }
    }
    Ok(())
}

#[cold]
pub(super) fn note_blocks<L: Layout>(s: &State<L>, sink: &mut Sink<L>) {
    sink.together();
    for &slot in s.battlefield() {
        for attacker in s.object(slot).blocked_attackers().iter() {
            sink.note(Event::Block {
                player: s.controller(slot),
                blocker: s.object_ref(slot),
                attacker: s.object_ref(attacker),
                block: BlockMade::Declared,
            });
        }
    }
    sink.apart();
}

/// Sends one [`Event::Blocked`] for each blocking pair, and one [`Event::Unblocked`] for each
/// attacking creature no blocker was declared for, to the trigger matcher, once the
/// declaration is complete and banding has spread its blocks, ordered by attacker and then
/// by blocker, each in the order they entered the battlefield. The first pair of each attacker
/// and of each blocker is marked, for the abilities that trigger once per creature
/// (see [CR 509.3c]): a "becomes blocked" ability "generally triggers only once each combat for
/// that creature, even if it's blocked by multiple creatures". A creature put onto the battlefield blocking was never
/// declared, so its event is raised as it enters (`zones::blocking`; see [CR 509.4]): "A creature put onto the battlefield
/// this way is 'blocking' but, for the purposes of trigger events and effects, it never
/// 'blocked.'" Only a game whose cards listen to these events raises them.
///
/// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
/// [CR 509.4]: https://yawgatog.com/resources/magic-rules/#R5094
#[cold]
#[inline(never)]
pub(super) fn raise_blocked_pairs<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let mut seen = Bitboard::<L::Slot>::EMPTY;
    let mut met = Bitboard::<L::Slot>::EMPTY;
    for i in 0..s.battlefield().len() {
        let attacker = s.battlefield()[i];
        if !s.object(attacker).is_attacking() {
            continue;
        }
        let mut first_for_attacker = true;
        for j in 0..s.battlefield().len() {
            let blocker = s.battlefield()[j];
            if !s.object(blocker).blocks(attacker) {
                continue;
            }
            let first_for_blocker = !seen.contains(blocker);
            seen.insert(blocker);
            let event = Event::Blocked {
                attacker: s.object_ref(attacker),
                blocker: s.object_ref(blocker),
                first_for_attacker,
                first_for_blocker,
                block: BlockMade::Declared,
            };
            first_for_attacker = false;
            met.insert(attacker);
            trigger::match_event(s, t, &event)?;
        }
        // No blocker was declared for it: "attacks and isn't blocked" (see CR 509.3g).
        if first_for_attacker && !s.object(attacker).is_blocked() {
            let event = Event::Unblocked {
                attacker: s.object_ref(attacker),
            };
            trigger::match_event(s, t, &event)?;
        }
    }
    // One declaration is one event for "one or more creatures become blocked" (see CR 603.2c).
    if t.can(Capability::WatchesCreaturesTogether) {
        trigger::together::match_together(s, t, EventKind::Blocked, met)?;
    }
    Ok(())
}
