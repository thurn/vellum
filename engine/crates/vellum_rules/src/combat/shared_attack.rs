//! One attack declared by a team that shares its turns: whose part of it is under way, and who pays
//! for which creatures (see [CR 805.10b]): "The active team has one combined attack, and that set of
//! attacking creatures must be legal as a whole."
//!
//! Each active player declares the creatures they control, in seat order, as parts of one
//! declaration. Requirements and restrictions are checked over the team's creatures together. A
//! player may finish once their teammates who are still to declare can complete a legal attack. After
//! the last of them the attackers tap, each player pays for their own creatures in seat order, and
//! the attack is announced once.
//!
//! In a game without shared turns the active player declares and pays for everything, and each
//! function here is one test that reads the seating.
//!
//! Implements: CR 805.10b
//!
//! [CR 805.10b]: https://yawgatog.com/resources/magic-rules/#R80510b

use super::{defenders, eligible_attackers, finish};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, Pending, State};
use crate::table::GameTable;

/// The active players whose part of the open declaration, or of the payment for it, is finished.
/// Nobody while no such question is open.
#[inline]
pub(crate) fn done<L: Layout>(s: &State<L>) -> PlayerSet {
    if let Pending::DeclareAttackers { done, .. }
    | Pending::PayingToAttack { done, .. }
    | Pending::PayingPartsToAttack { done, .. }
    | Pending::AgreeToAttack { done } = *s.pending()
    {
        done
    } else if let Pending::ColorForLife(ColorForLife::Attacking { done, .. }) = *s.pending() {
        done.0
    } else {
        PlayerSet::NOBODY
    }
}

/// The active player who declares attackers now, or pays for them: the first in seat order whose part
/// is not finished.
#[inline]
pub fn attacking_player<L: Layout>(s: &State<L>) -> Seat {
    if s.shares_turns() {
        after(s, done(s))
    } else {
        s.turn().active()
    }
}

/// The first active player in seat order who is not in `done`: the one who declares or pays once
/// those have.
#[inline]
pub(crate) fn after<L: Layout>(s: &State<L>, done: PlayerSet) -> Seat {
    if s.shares_turns() {
        first_after(s, done)
    } else {
        s.turn().active()
    }
}

#[cold]
#[inline(never)]
fn first_after<L: Layout>(s: &State<L>, done: PlayerSet) -> Seat {
    (s.active_players().without_all(done).in_seat_order())
        .next()
        .unwrap_or(s.turn().active())
}

/// The active players who declare once the one declaring now is finished. Nobody unless a team shares
/// its turns.
#[inline]
pub(super) fn later<L: Layout>(s: &State<L>) -> PlayerSet {
    if s.shares_turns() {
        let finished = done(s);
        (s.active_players().without_all(finished)).without(after(s, finished))
    } else {
        PlayerSet::NOBODY
    }
}

/// Who pays for the creature in `slot` to attack: the active player who controls it.
#[inline]
pub(super) fn payer_of<L: Layout>(s: &State<L>, slot: L::Slot) -> Seat {
    if s.shares_turns() {
        s.controller(slot)
    } else {
        s.turn().active()
    }
}

/// The creatures of `creatures`, all of them the attacking team's, that `player` declares and pays
/// for: all of them unless a team shares its turns.
#[inline]
pub(super) fn of_player<L: Layout>(
    s: &State<L>,
    creatures: Bitboard<L::Slot>,
    player: Seat,
) -> Bitboard<L::Slot> {
    if s.shares_turns() {
        creatures.filter(|slot| s.controller(slot) == player)
    } else {
        creatures
    }
}

/// The creatures that the player declaring now can still declare.
#[inline]
pub(super) fn declarable<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let able = eligible_attackers::<L, false>(s, t).collect();
    of_player(s, able, attacking_player(s))
}

/// The attackers that `player` declared and pays for.
#[inline]
pub(super) fn attackers_of<L: Layout>(s: &State<L>, player: Seat) -> Bitboard<L::Slot> {
    of_player(s, super::attack_cost::attacking(s), player)
}

/// Whether the creature in `slot` may still be declared: its controller has not finished.
#[inline]
pub(super) fn may_declare<L: Layout>(s: &State<L>, slot: L::Slot) -> bool {
    !s.shares_turns() || !done(s).contains(s.controller(slot))
}

/// `done` grown by the active players passed over for having no creature to attack with, up to the
/// first who has one. `None` if nobody is left to declare.
#[cold]
#[inline(never)]
pub(super) fn next_declaring<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut done: PlayerSet,
) -> Option<PlayerSet> {
    let able: Bitboard<L::Slot> = eligible_attackers::<L, false>(s, t).collect();
    for player in s.active_players().without_all(done).in_seat_order() {
        if able.any(|slot| s.controller(slot) == player) {
            return Some(done);
        }
        done.insert(player);
    }
    None
}

/// The players whose part is finished once the one declaring now finishes theirs, if a teammate
/// declares after them.
pub(crate) fn after_this_part<L: Layout>(s: &State<L>, t: &GameTable) -> Option<PlayerSet> {
    if !s.shares_turns() {
        return None;
    }
    let mut finished = done(s);
    finished.insert(after(s, finished));
    next_declaring(s, t, finished)
}

/// Opens the declaration of attackers for the first active player who has a creature to attack with,
/// if any.
#[cold]
#[inline(never)]
pub(super) fn begin<L: Layout>(s: &mut State<L>, t: &GameTable) {
    if let Some(done) = next_declaring(s, t, PlayerSet::NOBODY) {
        ask(s, done);
    }
}

fn ask<L: Layout>(s: &mut State<L>, done: PlayerSet) {
    s.ask(Pending::DeclareAttackers {
        attacker: None,
        done,
        most: u8::MAX,
    });
}

/// Goes on once the players of `done` have declared their part: the next teammate declares, or, after
/// the last of them, the attack stands ([CR 805.10b]): "The active team has one combined attack, and
/// that set of attacking creatures must be legal as a whole."
///
/// [CR 805.10b]: https://yawgatog.com/resources/magic-rules/#R80510b
#[inline]
pub(super) fn declare_next<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    if s.shares_turns()
        && let Some(done) = next_declaring(s, t, done)
    {
        ask(s, done);
        return Ok(());
    }
    finish::declare(s, t, sink)
}

/// The active player who pays for attackers once those of `done` have: the first in seat order with
/// an attacker. `None` if nobody is left.
#[cold]
#[inline(never)]
pub(super) fn next_paying<L: Layout>(s: &State<L>, done: PlayerSet) -> Option<(Seat, PlayerSet)> {
    let mut before = done;
    for player in s.active_players().without_all(done).in_seat_order() {
        if !attackers_of(s, player).is_empty() {
            return Some((player, before));
        }
        before.insert(player);
    }
    None
}

/// Goes on with the declaration after a player of the active team left the game, those of `done`
/// having declared. A declaration that can't be made legal any more starts over (see CR 508.1).
#[cold]
#[inline(never)]
pub(super) fn resume<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    let next = next_declaring(s, t, done);
    // With nobody left to declare, what is declared is legal if the last of them could finish.
    let last = s.active_players().in_seat_order().last();
    let whole = last.map_or(done, |last| s.active_players().without(last));
    ask(s, next.unwrap_or(whole));
    let decision = super::attack_decision(s, t, None)?;
    let legal = match next {
        Some(_) => !decision.is_empty(),
        None => (decision.candidates.options()).any(|option| option == crate::decision::Opt::Done),
    };
    if !legal {
        super::departed::withdraw(s, super::attack_cost::attacking(s));
        crate::continuous::layers::refresh(s, t, sink)?;
        s.settle_question();
        begin(s, t);
        return Ok(());
    }
    if next.is_none() {
        s.settle_question();
        if !super::attack_cost::attacking(s).is_empty() {
            return finish::declare(s, t, sink);
        }
    }
    Ok(())
}

/// Goes on with the open declaration: asks what `attacker`, just chosen, attacks, or with none for
/// the same player's next attacker.
#[inline]
pub(super) fn ask_attackers<L: Layout>(s: &mut State<L>, attacker: Option<L::Slot>) {
    let (done, most) = (done(s), defenders::attack_cost_most(s, attacking_player(s)));
    s.ask(Pending::DeclareAttackers {
        attacker,
        done,
        most,
    });
}
