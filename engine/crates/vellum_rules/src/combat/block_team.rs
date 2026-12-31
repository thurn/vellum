//! A defending team that blocks as one, where teams share their turns ([CR 805.10d]): "The defending
//! team has one combined block, and that set of blocking creatures must be legal as a whole."
//!
//! Each player declares for the creatures they control, in seat order, as parts of one declaration.
//! The last to finish ends it, and only then does anyone pay: each player whose blocks were chosen by
//! someone else first says whether they pay, and then each pays for their own creatures. After one
//! team the next in turn order declares. While players declare, the `done` of the open question holds the
//! teammates who have declared or can't block. While they pay it holds those who have paid, and
//! the teams that blocked before.
//!
//! Implements: CR 805.10d
//!
//! [CR 805.10d]: https://yawgatog.com/resources/magic-rules/#R80510d

use super::attack_cost::attacking;
use super::departed::{settle_blocks, withdraw_blocks};
use super::{attack_parts, block_cost, block_decision, can_declare_blockers_as, requirements};
use super::{blocks::blocks_declared, defenders};
use crate::PlayerSet;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{Pending, State};
use crate::table::GameTable;

/// The players whose blocks are one declaration with those of `player`: their team's still in the game
/// where teams share their turns, and otherwise `player` alone.
#[inline]
pub(super) fn players<L: Layout>(s: &State<L>, player: Seat) -> PlayerSet {
    if s.shares_turns() {
        s.turn_team(player).intersection(s.players())
    } else {
        PlayerSet::only(player)
    }
}

/// Who has declared before anyone does: nobody, or where teams share their turns the seats of nobody in
/// the game, so that a player missing from the `done` of a team that has declared left before they could.
#[inline]
pub(super) fn nobody<L: Layout>(s: &State<L>) -> PlayerSet {
    if s.shares_turns() {
        PlayerSet::EVERYONE.without_all(s.players())
    } else {
        PlayerSet::NOBODY
    }
}

/// Those of `done` who are of the teams that blocked before the team of `player`.
fn before<L: Layout>(s: &State<L>, done: PlayerSet, player: Seat) -> PlayerSet {
    done.without_all(s.turn_team(player)).union(nobody(s))
}

/// The player who declares now is finished, `done` being those finished before them. The next teammate
/// who can block declares, or else the team pays for its blocks.
#[cold]
#[inline(never)]
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut done: PlayerSet,
) -> Result<(), Full> {
    let Some(player) = defenders::declaring(s, done) else {
        return blocks_declared(s, t, sink);
    };
    done.insert(player);
    go_on(s, t, sink, player, done)
}

/// Asks the next teammate of `player` who isn't in `done` and can block, under the limit on what the
/// open declaration may cost, or has the team pay for its blocks.
fn go_on<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut done: PlayerSet,
) -> Result<(), Full> {
    let most = defenders::most(s);
    for next in players(s, player).without_all(done).in_seat_order() {
        if can_declare_blockers_as(s, t, next) {
            s.ask(Pending::DeclareBlockers {
                blocker: None,
                done,
                most,
            });
            return Ok(());
        }
        done.insert(next);
    }
    agree(s, t, sink, player, before(s, done, player))
}

/// Asks each teammate of `player` whose blocks someone else chose whether they pay for them, if they
/// cost anything, before anyone pays: a refusal takes back the whole declaration
/// ([`block_cost::answer`]). `agreed` holds those who have been asked, and the teams that blocked before.
pub(super) fn agree<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    agreed: PlayerSet,
) -> Result<(), Full> {
    let mut done = agreed;
    s.settle_question();
    for payer in players(s, player).without_all(agreed).in_seat_order() {
        if defenders::chooser(s, t, payer) != payer && block_cost::owes(s, t, payer)? {
            s.ask(Pending::AgreeToBlock { done });
            return Ok(());
        }
        done.insert(payer);
    }
    pay(s, t, sink, player, before(s, agreed, player))
}

/// Has the first teammate of `member` who isn't in `done` pay for their blocks, or once all have paid,
/// goes on to the next team.
fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    member: Seat,
    done: PlayerSet,
) -> Result<(), Full> {
    let mut left = players(s, member).without_all(done).in_seat_order();
    let Some(payer) = left.next() else {
        return next_team(s, t, sink, done);
    };
    if block_cost::owes(s, t, payer)? && !block_cost::pay_all(s, t, sink, payer, done)? {
        return Ok(());
    }
    attack_parts::blocks::pay_then_next(s, t, sink, done)
}

/// The player after those in `done` has paid for their blocks, or has nothing left to pay for because
/// no attacker is left. Their teammates pay next.
#[cold]
#[inline(never)]
pub(super) fn paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut done: PlayerSet,
) -> Result<(), Full> {
    let Some(player) = defenders::declaring(s, done).filter(|_| !attacking(s).is_empty()) else {
        return blocks_declared(s, t, sink);
    };
    done.insert(player);
    pay(s, t, sink, player, done)
}

/// Opens the declaration of the next team that can block, or ends the declaration of blockers.
fn next_team<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<(), Full> {
    s.settle_question();
    match defenders::next_blocking_player(s, t, done.union(nobody(s))) {
        Some((_, done)) => {
            s.ask(Pending::DeclareBlockers {
                blocker: None,
                done,
                most: u8::MAX,
            });
            Ok(())
        }
        None => blocks_declared(s, t, sink),
    }
}

/// Takes back the blocks of `player`, and of whoever blocks together with them, for they can't be
/// paid for or are refused, and has them declare again under the limit `most` on the cost. `done` are
/// those who declared or paid before.
#[cold]
#[inline(never)]
pub(super) fn declare_again<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    done: PlayerSet,
    most: u8,
) -> Result<(), Full> {
    withdraw_blocks(s, players(s, player));
    layers::refresh(s, t, sink)?;
    if !s.shares_turns() {
        return settle_blocks(s, t, sink, None, done, most);
    }
    let mut done = before(s, done, player);
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done,
        most,
    });
    for next in players(s, player).in_seat_order() {
        if can_declare_blockers_as(s, t, next) {
            s.ask(Pending::DeclareBlockers {
                blocker: None,
                done,
                most,
            });
            return Ok(());
        }
        done.insert(next);
    }
    next_team(s, t, sink, done)
}

/// Goes on with a team's open declaration once a player has left the game, `done` being those who
/// declared before and `most` the limit on what it may cost. What the team declared may have been legal only
/// with the creatures that left, and is then declared again.
#[cold]
#[inline(never)]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
    most: u8,
) -> Result<(), Full> {
    // The team some of whose members have declared, and others haven't or left before they could.
    let unfinished = (done.intersection(s.players()).in_seat_order())
        .find(|&player| !s.turn_team(player).without_all(done).is_empty());
    let Some(player) = unfinished.or_else(|| defenders::declaring(s, done)) else {
        return next_team(s, t, sink, done);
    };
    let stands = if players(s, player).without_all(done).is_empty() {
        requirements::blocks_stand(s, t, player)?
    } else {
        !block_decision(s, t, None)?.is_empty()
    };
    if stands {
        go_on(s, t, sink, player, done.union(nobody(s)))
    } else {
        declare_again(s, t, sink, player, done, most)
    }
}

/// Goes on once the player asked to pay for their blocks, or to agree to, has left the game. One who left pays
/// nothing, and their teammates who have blocked pay next, or are asked next if no one is `paying`
/// yet. `done` holds those who paid or agreed before.
#[cold]
#[inline(never)]
pub(super) fn settle_payer_left<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
    paying: bool,
) -> Result<(), Full> {
    if s.shares_turns()
        && !attacking(s).is_empty()
        && let Some(player) = defenders::declaring(s, done)
    {
        let blocks = |player| !block_cost::blockers(s, player).is_empty();
        if players(s, player).any(blocks) {
            s.settle_question();
            return if paying {
                pay(s, t, sink, player, done)
            } else {
                agree(s, t, sink, player, done)
            };
        }
    }
    settle_blocks(s, t, sink, None, done, u8::MAX)
}
