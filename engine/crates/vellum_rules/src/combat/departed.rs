//! Combat declarations that are open as a player leaves the game: they go on without the
//! creatures and the player that left (see [CR 800.4a] and see [CR 800.4j]).
//!
//! Every function here is called once the player and their objects are gone and the layers are
//! fresh, with the question still open.
//!
//! Implements: none. The combat module declares the rules of the declarations.
//!
//! [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
//! [CR 800.4j]: https://yawgatog.com/resources/magic-rules/#R8004j

use super::attack_cost::attacking;
use super::block_team;
use super::{attack_choices, attack_decision, block_cost, block_decision, blocks_declared};
use super::{blocking_player, can_declare_attackers, defenders, shared_attack};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::layers;
use crate::decision::{Opt, interchangeable};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AttackTarget, Pending, State};
use crate::table::GameTable;

/// Goes on with the attack declaration, `attacker` being the creature whose defender is still
/// to choose. An active player who left declares no more attackers. A creature that left, or that
/// can't be part of a legal attack any more, is no longer asked about. If the player declaring left
/// (`asked_left`) and their team goes on, the next teammate declares.
pub(crate) fn settle_attack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: Option<L::Slot>,
    asked_left: bool,
) -> Result<(), Full> {
    if !s.players().contains(s.turn().active()) {
        s.settle_question();
        return Ok(());
    }
    if s.shares_turns() && asked_left {
        return shared_attack::resume(s, t, sink, shared_attack::done(s));
    }
    let mut attacker = attacker.filter(|&slot| s.object(slot).is_attacking());
    if let Some(slot) = attacker
        && !may_still_attack(s, t, slot)?
    {
        withdraw(s, Bitboard::single(slot));
        attacker = None;
    }
    // Until its defender is chosen, a creature attacks the first defending player, who may be
    // the one who left. With one defending player remaining, nothing else sets it.
    if let Some(slot) = attacker
        && let Some(permanent) = s.permanent_at(slot)
        && let Some(player) = s.players_in_turn_order(s.defending_players()).next()
    {
        s.choose_attacked(permanent, AttackTarget::Player(player));
    }
    shared_attack::ask_attackers(s, attacker);
    if attack_decision(s, t, attacker)?.is_empty() {
        // The attackers declared so far can't be part of a legal declaration any more, so it
        // starts over (see CR 508.1).
        withdraw(s, attacking(s));
        if s.shares_turns() {
            layers::refresh(s, t, sink)?;
            s.settle_question();
            shared_attack::begin(s, t);
        } else if can_declare_attackers(s, t) {
            shared_attack::ask_attackers(s, None);
        } else {
            s.settle_question();
        }
    }
    Ok(())
}

/// Whether the creature in `slot`, just chosen to attack, could be chosen now that a player has
/// left. One that can't attack alone was perhaps chosen only because another creature could
/// attack the player who left beside it, and what it costs to attack the others may leave it
/// alone (see CR 508.1c).
fn may_still_attack<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<bool, Full> {
    let mut before = s.clone();
    withdraw(&mut before, Bitboard::single(slot));
    shared_attack::ask_attackers(&mut before, None);
    let offered = attack_decision(&before, t, None)?;
    // One creature stands for those like it.
    let stands = |other| other == slot || interchangeable(&before, other, slot);
    Ok((offered.candidates.options())
        .any(|option| matches!(option, Opt::Attack { slot: other, .. } if stands(other))))
}

/// Goes on with the block declaration. `blocker` names the creature and the defending player
/// who chose it. `done` names the defending players who have declared or were passed over.
/// `most` is the most creatures that the player now declaring may still be asked to pay for
/// ([`Pending::DeclareBlockers`]). A defending player who left is passed over (see CR 802.4). A blocker that returns to another
/// defender's control leaves combat (see CR 506.4): "A permanent is removed from combat ... if
/// its controller or protector changes".
pub(crate) fn settle_blocks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    blocker: Option<(L::Slot, Seat)>,
    done: PlayerSet,
    most: u8,
) -> Result<(), Full> {
    if let Some((slot, defender)) = blocker
        && s.object(slot).is_blocking()
    {
        let changed_controller = s.controller(slot) != defender;
        if !changed_controller && !block_decision(s, t, Some(slot))?.is_empty() {
            return Ok(());
        }
        if changed_controller || s.object(slot).blocked_attackers().iter().next().is_none() {
            withdraw(s, Bitboard::single(slot));
            layers::refresh(s, t, sink)?;
        }
    }
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done,
        most,
    });
    if s.shares_turns() {
        return block_team::settle(s, t, sink, done, most);
    }
    if let Some(player) = blocking_player(s)
        && block_decision(s, t, None)?.is_empty()
    {
        // Their blocks so far can't be part of a legal declaration any more, so theirs starts
        // over (see CR 509.1).
        withdraw_blocks(s, PlayerSet::only(player));
    }
    match defenders::next_blocking_player(s, t, done) {
        Some((_, next)) => {
            s.ask(Pending::DeclareBlockers {
                blocker: None,
                done: next,
                most: if next == done { most } else { u8::MAX },
            });
            Ok(())
        }
        None => blocks_declared(s, t, sink),
    }
}

/// Removes from combat the creatures of `players` declared as blockers, and makes unblocked
/// each attacker that none but they blocked.
pub(crate) fn withdraw_blocks<L: Layout>(s: &mut State<L>, players: PlayerSet) {
    let Some(player) = players.in_seat_order().next() else {
        return;
    };
    let theirs: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).is_blocking() && players.contains(s.controller(slot)))
        .collect();
    let freed = attacking(s).filter(|attacker| {
        let blockers = super::blockers_of(s, attacker);
        !blockers.is_empty() && (blockers & !theirs).is_empty()
    });
    withdraw(s, theirs);
    let mut freed = s.permanents_in(freed);
    while let Some(attacker) = s.next_permanent(&mut freed) {
        if let Some(target) = s.object(attacker.slot()).attack_target() {
            // Being declared again makes it an unblocked attacker of the same target.
            s.declare_attacker(attacker, player);
            s.choose_attacked(attacker, target);
        }
    }
}

pub(super) fn withdraw<L: Layout>(s: &mut State<L>, creatures: Bitboard<L::Slot>) {
    let mut creatures = s.permanents_in(creatures);
    while let Some(creature) = s.next_permanent(&mut creatures) {
        s.remove_from_combat(creature);
    }
}

/// Before `player` leaves: moves an open exert or enlist question about an attacker they own on
/// to the next attacker that will stay, since the place of theirs in battlefield order, which
/// the questions follow, goes with it. With none left the question is left as it is, for
/// [`settle_choice`] to end.
pub(crate) fn pass_over<L: Layout>(s: &mut State<L>, t: &GameTable, player: Seat) {
    loop {
        let theirs = |slot| s.object(slot).owner() == Some(player);
        let next = if let Pending::Exert { attacker } = *s.pending()
            && theirs(attacker)
        {
            attack_choices::after_exert(s, t, attacker)
        } else if let Pending::Enlist { attacker, .. } = *s.pending()
            && theirs(attacker)
        {
            attack_choices::after_enlist(s, t, attacker, u8::MAX)
        } else {
            return;
        };
        let Some(question) = next else {
            return;
        };
        s.ask(question);
    }
}

/// Goes on with an exert or enlist question about `attacker`: one that left is asked about no
/// more, and the attack goes on to any cost to attack.
pub(crate) fn settle_choice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: L::Slot,
) -> Result<(), Full> {
    if !s.players().contains(s.turn().active()) {
        s.settle_question();
        return Ok(());
    }
    if s.object(attacker).is_attacking() {
        return Ok(());
    }
    s.settle_question();
    super::finish::pay_then_announce(s, t, sink)
}

/// Goes on with paying the cost to attack. An active player who left pays nothing. If the one
/// attacking can no longer pay, the attack is not made (see CR 508.1). Where teams share their turns,
/// that is so of the creatures of the player who left (`asked_left`) or can't pay, and the next
/// teammate pays.
pub(crate) fn settle_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    asked_left: bool,
) -> Result<(), Full> {
    if attacking(s).is_empty() {
        s.settle_question();
    } else if s.shares_turns() {
        return settle_shared_payment(s, t, sink, asked_left);
    } else if matches!(s.pending(), Pending::PayingPartsToAttack { .. }) {
        super::attack_parts::settle(s, t, sink)?;
    } else if crate::engine::decision(s, t, sink)?.is_empty() {
        withdraw(s, attacking(s));
        s.settle_question();
    }
    Ok(())
}

/// [`settle_payment`] where teams share their turns and somebody still attacks.
#[cold]
#[inline(never)]
fn settle_shared_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    asked_left: bool,
) -> Result<(), Full> {
    let done = shared_attack::done(s);
    let theirs = shared_attack::attackers_of(s, shared_attack::after(s, done));
    if !asked_left && !theirs.is_empty() {
        if matches!(s.pending(), Pending::PayingPartsToAttack { .. }) {
            return super::attack_parts::settle(s, t, sink);
        }
        if !crate::engine::decision(s, t, sink)?.is_empty() {
            return Ok(());
        }
        withdraw(s, theirs);
        layers::refresh(s, t, sink)?;
    }
    s.settle_question();
    super::attack_cost::pay_after(s, t, sink, done)
}

/// Goes on with the question whether the active player pays for the attack another player chose for
/// them. An active player who left attacks with nothing. With the player who chose gone, or the
/// attack no longer legal or payable, the declaration is made again (see CR 508.1), and what the
/// attackers left cost is asked as it is now.
pub(crate) fn settle_attack_agreement<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    asked_left: bool,
) -> Result<(), Full> {
    let done = shared_attack::done(s);
    s.settle_question();
    if !s.players().contains(s.turn().active()) {
        return Ok(());
    }
    if s.shares_turns() && asked_left {
        return shared_attack::resume(s, t, sink, done);
    }
    s.ask(Pending::DeclareAttackers {
        attacker: None,
        done,
        most: u8::MAX,
    });
    let player = shared_attack::attacking_player(s);
    let stands = !shared_attack::attackers_of(s, player).is_empty()
        && defenders::attack_chooser(s, t) != player
        && (attack_decision(s, t, None)?.candidates.options()).any(|option| option == Opt::Done);
    if stands {
        return super::finish::finish_attack(s, t, sink);
    }
    withdraw(s, shared_attack::attackers_of(s, player));
    layers::refresh(s, t, sink)?;
    if s.shares_turns() {
        return shared_attack::resume(s, t, sink, done);
    }
    if !can_declare_attackers(s, t) {
        s.settle_question();
    }
    Ok(())
}

/// Goes on with the question whether the defending player pays for the blocks another player chose
/// for them, `done` being the defending players who declared before. One who left pays nothing,
/// and the next player declares. Blocks that can no longer be paid for are proposed again (see
/// CR 509.1), and what the blocks left cost is asked as it is now.
pub(crate) fn settle_block_agreement<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
    payer_left: bool,
) -> Result<(), Full> {
    if payer_left {
        return block_team::settle_payer_left(s, t, sink, done, false);
    }
    if attacking(s).is_empty() {
        return super::blocks::next_declaration(s, t, sink, done);
    }
    let Some(player) = blocking_player(s) else {
        return blocks_declared(s, t, sink);
    };
    if s.each_token(block_cost::blockers(s, player)).count()
        > u64::from(block_cost::most(s, t, player))
        || !block_cost::pays_declared(s, t, player)
        || !super::attack_parts::blocks::payable_beside(s, t, player, &[])
    {
        return block_team::declare_again(s, t, sink, player, done, u8::MAX);
    }
    if s.shares_turns() {
        return block_team::agree(s, t, sink, player, done);
    }
    if block_cost::pay_or_ask(s, t, sink, done)? {
        super::attack_parts::blocks::pay_then_next(s, t, sink, done)?;
    }
    Ok(())
}

/// Goes on with paying the cost to block, `done` being the defending players who declared before
/// the one paying. The total was locked in, so one who can still pay goes on. One who left pays
/// nothing, and the next player declares. One who can no longer pay makes the declaration again
/// (see CR 509.1). With no attacker left there is nothing to block, and nothing more is paid.
pub(crate) fn settle_block_payment<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    remaining: vellum_card::ManaCost<L::Mana>,
    done: PlayerSet,
    payer_left: bool,
) -> Result<(), Full> {
    if payer_left {
        return block_team::settle_payer_left(s, t, sink, done, true);
    }
    if attacking(s).is_empty() {
        return super::blocks::next_declaration(s, t, sink, done);
    }
    let Some(player) = blocking_player(s) else {
        return blocks_declared(s, t, sink);
    };
    let decision = if let Pending::ColorForLife(paying) = *s.pending() {
        crate::casting::color_for_life::special::decision(s, t, paying)?
    } else {
        block_cost::decision(s, t, sink, remaining)?
    };
    if decision.is_empty() {
        return block_team::declare_again(s, t, sink, player, done, u8::MAX);
    }
    Ok(())
}
