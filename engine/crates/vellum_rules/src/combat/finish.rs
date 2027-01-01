//! The end of the attack declaration: the attackers tap, any cost to attack is paid, and the
//! attack is announced for the triggers that see it.
//!
//! Implements: none. The combat module declares the rules of declaring attackers.

use super::{attack_agreement, attack_cost, attack_untapped, has, shared_attack, stacks};
use vellum_card::Span;
use vellum_kernel::memos::Met;
use vellum_kernel::reference::Permanent;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Keywords;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::{self, Sink};
use crate::state::{AttackTarget, Count, State, Tracker};
use crate::table::{Capability, GameTable};

/// Finishes the attack declaration: the attackers tap, any cost to attack is paid, then attack
/// triggers trigger.
///
/// [CR 508.1f](https://yawgatog.com/resources/magic-rules/#R5081f): "The active player taps the
/// chosen creatures. Tapping a creature when it's declared as an attacker isn't a cost; attacking
/// simply causes creatures to become tapped."
///
/// [CR 508.1g](https://yawgatog.com/resources/magic-rules/#R5081g): "If there are any optional
/// costs to attack with the chosen creatures (expressed as costs a player may pay "as" a creature
/// attacks), the active player chooses which, if any, they will pay."
///
/// [CR 508.1h](https://yawgatog.com/resources/magic-rules/#R5081h): "If any of the chosen
/// creatures require paying costs to attack, or if any optional costs to attack were chosen, the
/// active player determines the total cost to attack." The taps come first, so an attacker
/// that taps can't also tap for mana to pay ([`super::attack_cost`]).
///
/// The taps and the attack are kept as one group: the one declaration ([CR 508.1]: "First, the
/// active player declares attackers. This turn-based action doesn't use the stack."). A cost
/// to attack that asks how to pay it splits the group at the question.
///
/// Where teams share their turns, all of this waits until the last active player has declared
/// ([`shared_attack::declare_next`]).
///
/// [CR 508.1]: https://yawgatog.com/resources/magic-rules/#R5081
pub(super) fn finish_attack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let mut done = shared_attack::done(s);
    s.settle_question();
    if attack_agreement::possible(t) && attack_agreement::ask(s, t, done)? {
        return Ok(());
    }
    done.insert(shared_attack::after(s, done));
    shared_attack::declare_next(s, t, sink, done)
}

/// [`finish_attack`] once the attack stands: whoever pays for it has agreed to, or nobody had to.
pub(super) fn declare<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    sink.together();
    let declared = tap_and_declare(s, t, sink);
    sink.apart();
    declared
}

/// Has the turn remember that `attacker` was declared as an attacker.
#[inline]
pub(super) fn note_declared<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attacker: Permanent<L>,
) -> Result<(), Full> {
    // See CR 508.4: creatures put onto the battlefield attacking never "attacked"
    // for effects. Only a declaration pick records the turn's attack history.
    let counts_creatures = t
        .tally_place(Count::CreaturesAttacked, Span::ThisTurn)
        .is_some();
    let first = counts_creatures && !s.tracked(Tracker::AttackedThisTurn, attacker.slot());
    s.track(t, Tracker::AttackedThisTurn, attacker);
    if t.can(Capability::AttackedOrBlockedSinceUpkeep) {
        s.remember_attacked_or_blocked_since_upkeep(attacker.slot())?;
    }
    if t.can(Capability::AttackedThisCombat) {
        s.mark(
            attacker.slot(),
            vellum_kernel::memos::ObjectMarks::ATTACKED_THIS_COMBAT,
        )?;
        let declared = stacks::attacker_count(s, attacker.slot())?;
        let active = s.turn().active();
        s.count_by(t, Count::AttackersDeclaredThisCombat, active, declared)?;
    }
    if t.can(Capability::RemembersAttacks) {
        s.count_attack(attacker.slot())?;
        if t.can(Capability::ExiledRemembersAttacks) {
            s.count_attack_for_exiled(attacker.slot())?;
        }
    }
    let active = s.turn().active();
    // What kind of creature attacked is read with the effects on attacking creatures up to date.
    if !t.tallies().attack_filters().is_empty() {
        layers::refresh(s, t, sink)?;
    }
    s.note_attacker_kinds(t, active, attacker.slot())?;
    let count = stacks::attacker_count(s, attacker.slot())?;
    // A creature that attacks again in a later combat phase is still one creature.
    if first {
        s.count_by(t, Count::CreaturesAttacked, active, count)?;
    }
    s.count_by(t, Count::AttackersDeclared, active, count)
}

/// [`declare`], inside the group it opens.
#[inline]
fn tap_and_declare<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let attackers = attack_cost::attacking(s);
    if attack_agreement::possible(t) {
        attack_agreement::note_all(s, t, sink, attackers)?;
    }
    // Before anything about the attackers changes: what applied as each was declared.
    if t.can(Capability::ReadsForcedAttacks) {
        super::requirements::note_attackers(s, t, attackers)?;
    }
    tap_attackers(s, t, sink, attackers)?;
    // The costs to attack are paid after, as an event of their own (see CR 508.1j).
    s.end_event();
    // An optional cost paid as a creature attacks, as exert is, is chosen before the total
    // cost to attack is determined (see CR 508.1g and see CR 508.1h). A question splits the
    // group, and its answer goes on from `pay_then_announce`.
    if t.can(Capability::AttackChoices) && super::attack_choices::ask(s, t, sink)? {
        return Ok(());
    }
    if attack_cost::possible(t) {
        return attack_cost::pay_then_announce(s, t, sink);
    }
    announce_attack(s, t, sink, attackers)
}

/// The rest of the declaration once the choices made as creatures attack are made: any cost
/// to attack is paid, then the attack is announced.
pub(super) fn pay_then_announce<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if attack_cost::possible(t) {
        return attack_cost::pay_then_announce(s, t, sink);
    }
    announce_attack(s, t, sink, attack_cost::attacking(s))
}

/// Taps the attackers without vigilance, in battlefield order.
#[inline]
fn tap_attackers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    // An effect may keep some of them from tapping, which is not vigilance.
    let kept = attack_untapped::kept_untapped(s, t, sink, attackers)?;
    // In battlefield order, never slot order: the taps' events are seen in this order, and a
    // slot number says nothing about a card (architecture §13). Tapping moves nothing. A
    // sole attacker has no order, and needs no walk of the battlefield.
    let tap = |s: &mut State<L>, sink: &mut Sink<L>, slot| {
        // Recording attackers or tapping an earlier attacker can dirty derived results before
        // checking vigilance on this one.
        layers::refresh(s, t, sink)?;
        if has(s, slot, Keywords::VIGILANCE) {
            return Ok(());
        }
        let Some(permanent) = s.permanent_at(slot) else {
            return Ok(());
        };
        event::tap_attacker(s, t, sink, permanent)
    };
    let mut untapped = attackers.filter(|slot| !kept.contains(slot));
    // A stack of attackers taps as one.
    if attackers.one_per_stack().several() {
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            if untapped.contains(slot) {
                untapped.remove(slot);
                tap(s, sink, slot)?;
                if untapped.is_empty() {
                    break;
                }
            }
        }
    }
    if let Some(slot) = untapped.one_per_stack().sole() {
        tap(s, sink, slot)?;
    }
    Ok(())
}

/// The attack itself, once the attackers have tapped and any cost is paid: the event attack
/// triggers see.
///
/// [CR 508.3a](https://yawgatog.com/resources/magic-rules/#R5083a): "An ability that reads
/// "Whenever [a creature] attacks, . . ." triggers if that creature is declared as an attacker. ...
/// Such abilities won't trigger if a creature is put onto the battlefield attacking." The event
/// names only the declared attackers (see [CR 508.4]): creatures put onto the battlefield attacking,
/// "for the purposes of trigger events and effects, ... never 'attacked.'"
///
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
#[inline]
pub(super) fn announce_attack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    s.end_event();
    if attackers.is_empty() {
        return Ok(());
    }
    for count in [
        Count::AttackedPlayers,
        Count::AttackedPlayersThemselves,
        Count::AttackedPlayersThisCombat,
    ] {
        if t.tally_place(count, Span::ThisTurn).is_some() {
            note_attacked(s, t, attackers, count)?;
        }
    }
    if t.can(Capability::RemembersAttacks) || t.can(Capability::RemembersCombats) {
        note_players_attacked(s, t, attackers)?;
    }
    if t.tallies().met().contains(&Met::AttackedPlayer) {
        note_attacked_you(s, t, attackers)?;
    }
    // Read with the effects on attacking creatures up to date, and only of those declared: one put
    // onto the battlefield attacking never "attacked" (see CR 508.4).
    if (t.tally_place(Count::AttackedPowerThisCombat, Span::ThisTurn)).is_some() {
        layers::refresh(s, t, sink)?;
        s.note_attacked_power(t, s.turn().active(), attackers)?;
    }
    // Each creature becomes an attacking one at the same time (see CR 508.1k), and the layers are
    // brought up to date again before the attack triggers, for a static ability that counts them.
    if (t.tallies().met_counts().iter()).any(|(met, _)| matches!(met, Met::Attacked(_))) {
        layers::refresh(s, t, sink)?;
        s.note_attackers_matching(t, s.turn().active(), attackers)?;
        layers::refresh(s, t, sink)?;
    }
    // What kind of creature attacked is read with the effects on attacking creatures up to date.
    if t.can(Capability::AttackedPlayersWith) {
        layers::refresh(s, t, sink)?;
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            if attackers.contains(slot)
                && let Some(AttackTarget::Player(player)) = s.object(slot).attack_target()
            {
                s.note_attacked_with(t, slot, player)?;
            }
        }
    }
    if t.can(Capability::CombatDeclarations) {
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            if attackers.contains(slot) {
                s.remember_declaration(slot)?;
            }
        }
    }
    if t.can(Capability::RemembersLastTurnsAttackers) {
        for i in 0..s.battlefield().len() {
            let slot = s.battlefield()[i];
            if attackers.contains(slot) {
                s.remember_attack_this_turn(slot)?;
            }
        }
    }
    if t.can(Capability::AttackedBattle) {
        note_attacks_on_battles(s, attackers)?;
    }
    let declared = s.declare_attack(s.permanents_in(attackers));
    event::settle(s, t, sink, declared)
}

/// Marks each of `attackers` that attacks a battle ([`State::note_attacked_battle`]), in battlefield
/// order, for a card that asks whether a creature attacked one this turn.
#[cold]
#[inline(never)]
fn note_attacks_on_battles<L: Layout>(
    s: &mut State<L>,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if attackers.contains(slot)
            && matches!(
                s.object(slot).attack_target(),
                Some(AttackTarget::Battle(_))
            )
        {
            s.note_attacked_battle(slot)?;
        }
    }
    Ok(())
}

/// Has each of `attackers` remember the player it attacks ([`Met::AttackedPlayer`]), for "that
/// attacked you this turn" (see CR 508.6). One that attacks a planeswalker or a battle remembers
/// nobody.
#[cold]
#[inline(never)]
fn note_attacked_you<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if attackers.contains(slot)
            && let Some(AttackTarget::Player(player)) = s.object(slot).attack_target()
        {
            s.note_met(t, slot, &|_, met, you| {
                met == Met::AttackedPlayer && you == player
            })?;
        }
    }
    Ok(())
}

/// Has each of `attackers` that attacks a player remember them, for this turn
/// ([`State::note_player_attacked`]) or for the next combat ([`State::remember_attack_on`]), as the
/// cards of the game ask (see CR 508.6). One that attacks a planeswalker or a battle has not attacked its controller or protector.
#[cold]
#[inline(never)]
fn note_players_attacked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for i in 0..s.battlefield().len() {
        let slot = s.battlefield()[i];
        if attackers.contains(slot)
            && let Some(AttackTarget::Player(player)) = s.object(slot).attack_target()
        {
            if t.can(Capability::RemembersAttacks) {
                s.note_player_attacked(slot, player);
            }
            if t.can(Capability::RemembersCombats) {
                s.remember_attack_on(slot, player)?;
            }
        }
    }
    Ok(())
}

/// Notes whom the active player attacks with `attackers` (see [CR 508.6]): "A player has
/// “attacked [a player]” if the first player declared one or more creatures as attackers attacking
/// the second player". An attack on a planeswalker is noted for the player who controls it now in
/// [`Count::AttackedPlayers`], for a card that asks who attacked "you or a planeswalker you
/// control", and not in [`Count::AttackedPlayersThemselves`] or
/// [`Count::AttackedPlayersThisCombat`]. One on a battle is in none.
///
/// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
#[cold]
#[inline(never)]
fn note_attacked<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
    count: Count,
) -> Result<(), Full> {
    // The order is nothing: each attacker adds a player to a set.
    let attacked =
        (attackers.one_per_stack()).fold(PlayerSet::default(), |mut attacked, attacker| {
            match s.object(attacker).attack_target() {
                Some(AttackTarget::Player(player)) => attacked.insert(player),
                Some(AttackTarget::Planeswalker(walker)) if count == Count::AttackedPlayers => {
                    attacked.insert(s.controller(walker));
                }
                Some(
                    AttackTarget::Planeswalker(_)
                    | AttackTarget::Battle(_)
                    | AttackTarget::Removed
                    | AttackTarget::RemovedPlaneswalker(_),
                )
                | None => {}
            }
            attacked
        });
    s.note_attacked_players(t, count, s.turn().active(), attacked)
}
