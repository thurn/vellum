//! Tokens of several kinds, or created by several players, that one instruction creates: they
//! enter as one event, so "whenever one or more tokens enter" triggers once for all of them.
//!
//! Implements: none. Creates tokens under the rules its parent module declares.

use vellum_card::Arrival;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{attacked_players, create_batch, make_added, reclaim_token_slots, sized_x, stack};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::interpret::Run;
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement::event::{self, Entry, Event, Reason, Sink};
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zones::arrival;

/// How many kinds of token a [`Small`](crate::layout::Small) game creates in one instruction. One
/// that creates more goes on in the layout that grows.
const KINDS: usize = 16;

/// Kinds of token to create: the copiable values, how many, and the X each remembers.
pub(super) type Kinds<L> =
    <L as Layout>::Queue<(Copiable<L>, <L as Layout>::Count, <L as Layout>::Count), KINDS>;

/// Adds `count` tokens with the values `what` that remember `x` to `kinds`, with those of the same
/// kind if it has any.
pub(super) fn add_kind<L: Layout>(
    kinds: &mut Kinds<L>,
    what: Copiable<L>,
    count: L::Count,
    x: L::Count,
) -> Result<(), Full> {
    let same = (kinds.as_mut_slice().iter_mut()).find(|kind| kind.0 == what && kind.2 == x);
    if let Some((_, had, _)) = same {
        *had = had.checked_add(count).ok_or(Full::here())?;
        return Ok(());
    }
    kinds.push((what, count, x))
}

/// Has each of `players` create the tokens `kinds` says, arriving as `arrival` says, all in one
/// event, as an instruction that several players follow is (see CR 608.2f). Tokens that several players create attacking are created a player at
/// a time, because only one of them can be the attacking player (see CR 506.3b). Returns the
/// tokens.
pub(super) fn create_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: PlayerSet,
    kinds: &[(Copiable<L>, L::Count, L::Count)],
    arrival: Arrival,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut created = Bitboard::EMPTY;
    if kinds.is_empty() {
        return Ok(created);
    }
    let counters = arrival::counters(run, arrival)?;
    if players.sole().is_none() && arrival.attacking.is_none() {
        let by = run.state().players_in_turn_order(players);
        let entry = arrival::entry(arrival, counters);
        let may_stack = entry.counters.is_none();
        return Ok(create_together(run.game(), by, kinds, entry, may_stack)?);
    }
    let defending = attacked_players(run, arrival);
    for player in run.state().players_in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let make = |game: &mut Game<'_, L>, entry: Entry<L>, may_stack: bool| match *kinds {
            [(what, count, x)] => {
                let entry = Entry { x, ..entry };
                // An X/X token's copies remember its X, and so are not one stack.
                let may_stack = may_stack && x.is_zero();
                create_batch(game, player, what, count, entry, may_stack)
            }
            _ => create_together(game, std::iter::once(player), kinds, entry, may_stack),
        };
        created |= arrival::arrive(
            game,
            resolution,
            player,
            (arrival, counters),
            defending,
            make,
        )?;
    }
    Ok(created)
}

/// The tokens one player creates in an event: the values, number and X of each kind, after
/// replacement effects, and the tokens those add beside them.
struct Created<L: Layout> {
    controller: Seat,
    kinds: Vec<(Copiable<L>, L::Count, L::Count)>,
    added: crate::replacement::AddedTokens<L>,
}

/// Creates the tokens `kinds` says for each of `players`, entering together as `entry` says but
/// each with the face up and the X of its own kind, then has one `TokensCreated` event follow for
/// each player. `may_stack` says whether several tokens of a kind may be one stack.
#[cold]
#[inline(never)]
fn create_together<L: Layout>(
    game: &mut Game<'_, L>,
    players: impl Iterator<Item = Seat>,
    kinds: &[(Copiable<L>, L::Count, L::Count)],
    entry: Entry<L>,
    may_stack: bool,
) -> Result<Bitboard<L::Slot>, Full> {
    // Every player's replacement effects are asked about before any token is made.
    let mut each = Vec::new();
    for controller in players {
        // See CR 800.4b: "If a token would be created under the control of a player who has left
        // the game, no token is created."
        if game.state.has_departures() && !game.state.players().contains(controller) {
            continue;
        }
        each.push(replaced(game, controller, kinds)?);
    }
    let (s, t) = (&mut *game.state, game.table);
    let (mut tokens, mut added) = (Bitboard::EMPTY, Bitboard::EMPTY);
    let mut own = Vec::new();
    let mut theirs = Vec::new();
    for player in &each {
        let before = tokens;
        for &(what, count, x) in &player.kinds {
            let what = what.as_entering(t);
            let stacks = may_stack && x.is_zero();
            let by = player.controller;
            let (made, face) =
                make_kind(s, t, game.sink, by, what, count.to_u64(), stacks, tokens)?;
            own.extend(
                made.sorted(|slot| slot)
                    .into_iter()
                    .map(|slot| (slot, face, x)),
            );
            tokens |= made;
        }
        if !player.added.is_empty() {
            let beside = make_added(s, t, game.sink, player.controller, &player.added, tokens)?;
            added |= beside;
            tokens |= beside;
        }
        theirs.push((player.controller, tokens & !before));
    }
    if tokens.is_empty() {
        return Ok(tokens);
    }
    game.sink.added = added;
    game.sink.kinds = own;
    let (to, reason) = (Zone::Battlefield, Reason::Created);
    let moved = event::move_batch(s, t, game.sink, tokens, to, reason, entry);
    game.sink.added = Bitboard::EMPTY;
    game.sink.kinds.clear();
    moved?;
    for (controller, tokens) in theirs {
        game.settle(Event::TokensCreated { controller, tokens })?;
    }
    Ok(tokens)
}

/// What `controller` creates in place of the tokens `kinds` says, once replacement effects have
/// applied to all of them as one event.
fn replaced<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    kinds: &[(Copiable<L>, L::Count, L::Count)],
) -> Result<Created<L>, Full> {
    let mut added = crate::replacement::AddedTokens::<L>::new();
    let mut counts: Vec<_> = kinds.iter().map(|&(_, count, _)| count).collect();
    crate::replacement::tokens_of_kinds(game, controller, &mut counts, &mut added)?;
    let mut total = L::Count::ZERO;
    for &count in &counts {
        total = total.checked_add(count).ok_or(Full::here())?;
    }
    let kinds = match crate::replacement::copies_instead(game, controller, total)? {
        // Every one of them is a copy of this instead (see CR 707.2).
        Some(host) => {
            let what = game.state.copiable(host);
            let x = sized_x(game.table, what, game.state.x_of(host));
            vec![(what, total, x)]
        }
        None => (kinds.iter().zip(counts))
            .map(|(&(what, _, x), count)| (what, count, x))
            .collect(),
    };
    Ok(Created {
        controller,
        kinds,
        added,
    })
}

/// Makes `count` tokens with the values `what` under `controller`'s control, not yet on the
/// battlefield, in slots other than those `taken`: one stack of them if `may_stack` and they can
/// be one, or else each in its own slot. Returns the slots and the face the tokens enter with up.
#[allow(
    clippy::too_many_arguments,
    reason = "the state, table and sink it makes them in, and what to make"
)]
pub(super) fn make_kind<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    controller: Seat,
    what: Copiable<L>,
    count: u64,
    may_stack: bool,
    taken: Bitboard<L::Slot>,
) -> Result<(Bitboard<L::Slot>, FaceIx), Full> {
    let mut made = Bitboard::EMPTY;
    // A copy of a double-faced permanent enters with the same face up (see CR 707.8a).
    let mut face = what.record(t).1;
    let stacked = may_stack && count > 1 && stack::can_stack(t, &what);
    for _ in 0..if stacked { 1 } else { count } {
        let free = |s: &State<L>| {
            L::Slot::pool().find(|&slot| {
                s.object(slot).zone() == Zone::Nowhere
                    && !taken.contains(slot)
                    && !made.contains(slot)
            })
        };
        let slot = if let Some(slot) = free(s) {
            slot
        } else {
            reclaim_token_slots(s, t, sink)?;
            free(s).ok_or(Full::here())?
        };
        if stacked {
            s.make_token_stack(t, slot, controller, what, count)?;
        } else {
            face = s.make_token(t, slot, controller, what)?;
        }
        made.insert(slot);
    }
    Ok((made, face))
}

/// Has the token in `slot`, one of several kinds entering together, enter with the face up and
/// the X of its own kind ([`Sink::kinds`]).
#[cold]
#[inline(never)]
pub(crate) fn enter_as_its_kind<L: Layout>(sink: &Sink<L>, slot: L::Slot, entry: &mut Entry<L>) {
    if let Some(&(_, face, x)) = sink.kinds.iter().find(|&&(token, ..)| token == slot) {
        entry.face = face;
        entry.x = x;
    }
}
