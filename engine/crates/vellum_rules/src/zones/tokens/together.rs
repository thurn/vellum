//! Tokens of several kinds, or created by several players, that one instruction creates: they
//! enter as one event, so "whenever one or more tokens enter" triggers once for all of them.
//! Copies that enter attached to a permanent, each as it may be, enter so too, and so do the
//! tokens that an instruction creates attached to each of several objects.
//!
//! Implements: none. Creates tokens under the rules its parent module declares.

use vellum_card::{Amount, Arrival, CardDef, Objects, Players, Subtype};
use vellum_kernel::event::OwnEntry;
use vellum_kernel::memos::Inherited;
use vellum_kernel::reference::Permanent;
use vellum_kernel::{Attachment, Number as _, UnsignedNumber as _};

use super::{
    as_copied, attacked_players, create_batch, inherited, make_added, reclaim_token_slots, stack,
};
use crate::PlayerSet;
use crate::actions::attach::may_equip_in;
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement::event::{self, Entry, Event, Reason, Sink};
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zones::arrival;

/// How many kinds of token a [`Small`](crate::layout::Small) game creates in one instruction. One
/// that creates more goes on in the layout that grows.
const KINDS: usize = 16;

/// Kinds of token to create: the copiable values, how many, and what each remembers.
pub(super) type Kinds<L> =
    <L as Layout>::Queue<(Copiable<L>, <L as Layout>::Count, Inherited<L>), KINDS>;

/// Adds `count` tokens with the values `what` that remember `kept` to `kinds`, with those of the same
/// kind if it has any.
pub(super) fn add_kind<L: Layout>(
    kinds: &mut Kinds<L>,
    what: Copiable<L>,
    count: L::Count,
    kept: Inherited<L>,
) -> Result<(), Full> {
    let same = (kinds.as_mut_slice().iter_mut()).find(|kind| kind.0 == what && kind.2 == kept);
    if let Some((_, had, _)) = same {
        *had = had.checked_add(count).ok_or(Full::here())?;
        return Ok(());
    }
    kinds.push((what, count, kept))
}

/// Creates the listed kinds in one event (see CR 701.7a and see CR 608.2f).
pub(crate) fn create_group<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    tokens: &[(&'static CardDef, u8)],
) -> Result<Outcome<L>, Stop> {
    let listed = (tokens.iter())
        .filter(|(_, count)| *count != 0)
        .map(|&(token, count)| (token, Amount::Fixed(count)));
    create_kinds(run, player, listed)
}

/// Creates `count` tokens of each of `tokens` in one event, as "create X 1/1 white Halfling
/// creature tokens and X Food tokens" does (see CR 701.7a: "To create one or more tokens with
/// certain characteristics, put the specified number of tokens with the specified
/// characteristics onto the battlefield.").
pub(crate) fn create_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    tokens: &[&'static CardDef],
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    create_kinds(run, player, tokens.iter().map(|&token| (token, count)))
}

fn create_kinds<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    tokens: impl Iterator<Item = (&'static CardDef, Amount)>,
) -> Result<Outcome<L>, Stop> {
    let mut kinds = Kinds::<L>::default();
    let players = run.scene().players(player);
    for (token, count) in tokens {
        let what = super::defined(run, token)?;
        let kept = super::creator_kept(super::entry_link(run, token));
        let count = run.scene().amount(count)?;
        if !count.is_zero() {
            add_kind(&mut kinds, what, count, kept)?;
        }
    }
    let tokens = create_for(run, players, kinds.as_slice(), Arrival::NONE)?;
    Ok(super::created(run, tokens)?)
}

/// The permanents on the battlefield that copies arriving as `arrival` says enter attached to
/// ([`Arrival::attached_to`]).
fn named_hosts<L: Layout>(run: &Run<'_, '_, L>, arrival: Arrival) -> Bitboard<L::Slot> {
    (arrival.attached_to).map_or(Bitboard::EMPTY, |&hosts| run.permanents(hosts).slots())
}

/// Whether copies arriving as `arrival` says would enter attached to a permanent that has left.
#[inline]
pub(super) fn host_left<L: Layout>(run: &Run<'_, '_, L>, arrival: Arrival) -> bool {
    arrival.attached_to.is_some() && named_hosts(run, arrival).is_empty()
}

/// The permanents that `to` names, in the order the engine holds them, each token of a stack split
/// off into a slot of its own, since each gets a token attached to it. "It" names one object, even
/// one in a stack of those that entered with it, and so does the token that the instruction before
/// created.
pub(crate) fn split_hosts<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Vec<L::Slot>, Full> {
    // "Attached to [the token just created]" is one token too, where a replacement effect had more
    // than one created: each copy is made once, and not once for each of them.
    let created = matches!(to, Objects::Those | Objects::Matching(&Objects::Those, _));
    let most = if created { 1 } else { usize::MAX };
    split_slots(run, to, most, created || to == Objects::TriggeredOn)
}

/// Every permanent that `to` names, for an instruction that does something "for each of" them, such
/// as "for each of those tokens": each token of a stack is split off, however `to` names them.
pub(crate) fn split_each_host<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
) -> Result<Vec<L::Slot>, Full> {
    split_slots(run, to, usize::MAX, false)
}

/// Splits one token off each of the first `most` slots that `to` names, and the rest of each
/// stack too unless `one` says that a slot names a single object.
fn split_slots<L: Layout>(
    run: &mut Run<'_, '_, L>,
    to: Objects,
    most: usize,
    one: bool,
) -> Result<Vec<L::Slot>, Full> {
    let named = run
        .permanents(to)
        .slots()
        .one_per_stack()
        .sorted(|slot| slot);
    let game = run.game();
    let mut hosts = Vec::new();
    for slot in named.into_iter().take(most) {
        let most = if one { 1 } else { u64::MAX };
        let tokens = stack::apart(game.state, game.sink, Bitboard::single(slot), most)?;
        hosts.extend(tokens.one_per_stack().sorted(|slot| slot));
    }
    Ok(hosts)
}

/// What the tokens that [`create_together`] creates enter attached to.
#[derive(Clone, Copy)]
enum Hosts<'a, L: Layout> {
    /// Nothing.
    None,
    /// Those of each kind, the permanent in the same place of this list, each that may be
    /// ([`attached`]). The list starts again as that of [`Hosts::Each`] does.
    IfMayBe(&'a [L::Slot]),
    /// Those of each kind, an Aura, the permanent in the same place of this list, which starts
    /// again for a player who creates the kinds more than once.
    Each(&'a [L::Slot]),
}

/// Has each of `players` create one `what`, an Aura, attached to each of the permanents in
/// `hosts`, all in one event (see CR 608.2f). An Aura that can't enchant its host isn't created
/// (see CR 303.4i). Returns the tokens.
pub(crate) fn create_on_each<L: Layout>(
    game: &mut Game<'_, L>,
    players: impl Iterator<Item = Seat>,
    what: Copiable<L>,
    hosts: &[L::Slot],
) -> Result<Bitboard<L::Slot>, Full> {
    let kinds = vec![(what, L::Count::ONE, Inherited::NOTHING); hosts.len()];
    let hosts = Hosts::Each(hosts);
    let by = creators(game, players)?;
    create_together(game, &by, &kinds, Entry::default(), false, hosts)
}

/// Has the players in each of `players` create `count` of `token`, all in one event (see
/// CR 608.2f). Each set comes with how many objects it stands for. A player who is in
/// several of the sets creates that many for each object of each, and
/// their replacement effects apply once to all of those. The outcome is the tokens.
pub(crate) fn create_by_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: &[(PlayerSet, u64)],
    token: &'static CardDef,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(count)?;
    let everyone = run.state().players();
    let mut per_player = Vec::new();
    for player in run.state().players_in_turn_order(everyone) {
        let mut total = L::Count::ZERO;
        for &(_, times) in players.iter().filter(|(set, _)| set.contains(player)) {
            let made = u64::try_from(count.to_i64()).unwrap_or_default();
            let made = L::Count::try_from_u64(made.saturating_mul(times)).ok_or(Full::here())?;
            total = total.checked_add(made).ok_or(Full::here())?;
        }
        if !total.is_zero() {
            per_player.push((player, total));
        }
    }
    if per_player.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let kept = super::creator_kept(super::entry_link(run, token));
    let what = super::defined(run, token)?;
    let tokens = create_each_count(run, &per_player, what, kept, Arrival::NONE)?;
    Ok(super::created(run, tokens)?)
}

/// [`ChoiceEffect::CreateCopiesForControllers`](vellum_card::ChoiceEffect): "for each creature
/// token on the battlefield, its controller creates a token that's a copy of that creature"
/// (see CR 707.2). The copies of every player enter as one event (see CR 608.2f). The outcome is
/// the tokens.
#[cold]
#[inline(never)]
pub(crate) fn create_copies_for_controllers<L: Layout>(
    run: &mut Run<'_, '_, L>,
    of: Objects,
) -> Result<Outcome<L>, Full> {
    let table = run.game().table;
    // All read before any token is made, so no copy is copied.
    let mut originals = run.permanents(of);
    let mut originals_read = Vec::new();
    while let Some(object) = run.state().next_permanent(&mut originals) {
        let slot = object.slot();
        let what = run.state().copiable_to_copy(slot);
        let kept = inherited(table, what, run.state().inherited(table, slot));
        let copies = super::of_each(L::Count::ONE, run.state().multiplicity(slot))?;
        originals_read.push((
            run.state().controller(slot),
            as_copied(table, what),
            copies,
            kept,
        ));
    }
    let everyone = run.state().players();
    let players: Vec<Seat> = run.state().players_in_turn_order(everyone).collect();
    let game = run.game();
    let mut by: Vec<(Seat, Kinds<L>)> = Vec::new();
    for player in players {
        if originals_read
            .iter()
            .all(|&(controller, ..)| controller != player)
        {
            continue;
        }
        let creator = crate::replacement::creator(game, player)?;
        let had = by.iter().position(|(seat, _)| *seat == creator);
        let at = had.unwrap_or_else(|| {
            by.push((creator, Kinds::<L>::default()));
            by.len() - 1
        });
        for &(controller, what, copies, kept) in &originals_read {
            if controller == player {
                add_kind(&mut by[at].1, what, copies, kept)?;
            }
        }
    }
    let mut each = Vec::with_capacity(by.len());
    for (controller, kinds) in &by {
        each.push(replaced(game, *controller, kinds.as_slice())?);
    }
    let tokens = enter_together(game, &each, Entry::default(), true, Hosts::None, None)?;
    super::created(run, tokens)
}

/// Has each of `players` create the tokens `kinds` says, arriving as `arrival` says, all in one
/// event, as an instruction that several players follow is (see CR 608.2f). Tokens that several players create attacking are created a player at
/// a time, because only one of them can be the attacking player (see CR 506.3b). Returns the
/// tokens.
pub(super) fn create_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: PlayerSet,
    kinds: &[(Copiable<L>, L::Count, Inherited<L>)],
    arrival: Arrival,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut created = Bitboard::EMPTY;
    if kinds.is_empty() {
        return Ok(created);
    }
    let counters = arrival::counters(run, arrival)?;
    let hosts = match arrival.attached_to {
        Some(&hosts) => split_hosts(run, hosts)?,
        None => Vec::new(),
    };
    // "For each other attacking creature you control, create a token that's a copy of that Aura
    // attached to that creature": each kind once for each permanent, all in one event.
    let on_each: Vec<_>;
    let kinds = if hosts.len() > 1 {
        on_each = (kinds.iter())
            .flat_map(|&kind| std::iter::repeat_n(kind, hosts.len()))
            .collect();
        on_each.as_slice()
    } else {
        kinds
    };
    if arrival.attacking.is_none() && (players.sole().is_none() || !hosts.is_empty()) {
        let by = run.state().players_in_turn_order(players);
        let entry = arrival::entry(arrival, counters);
        let may_stack = entry.counters.is_none();
        let game = run.game();
        let by = creators(game, by)?;
        return Ok(create_together(
            game,
            &by,
            kinds,
            entry,
            may_stack,
            if hosts.is_empty() {
                Hosts::None
            } else {
                Hosts::IfMayBe(&hosts)
            },
        )?);
    }
    let defending = attacked_players(run, arrival);
    for player in run.state().players_in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let make = |game: &mut Game<'_, L>, creator, entry: Entry<L>, may_stack| match *kinds {
            [(what, count, kept)] => {
                let entry = entry.inheriting(kept);
                // An X/X token's copies remember its X, and so are not one stack.
                let may_stack = may_stack && kept.x.is_zero();
                create_batch(game, creator, what, count, entry, may_stack)
            }
            _ => create_together(game, &[(creator, 1)], kinds, entry, may_stack, Hosts::None),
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

/// The tokens one player creates in an event: the values, number and memory of each kind, after
/// replacement effects, and the tokens those add beside them.
struct Created<L: Layout> {
    controller: Seat,
    kinds: Vec<(Copiable<L>, L::Count, Inherited<L>)>,
    added: crate::replacement::AddedTokens<L>,
    /// For each of `kinds`, whether an effect made them other tokens instead, attached to
    /// nothing.
    instead: Vec<bool>,
}

/// The players who create the tokens that an effect would have each of `players` create, once every
/// effect that has another player create them has applied ([`crate::replacement::creator`]), and
/// for how many of `players` each creates them.
fn creators<L: Layout>(
    game: &mut Game<'_, L>,
    players: impl Iterator<Item = Seat>,
) -> Result<Vec<(Seat, usize)>, Full> {
    let mut by: Vec<(Seat, usize)> = Vec::new();
    for player in players {
        let creator = crate::replacement::creator(game, player)?;
        match by.iter_mut().find(|(seat, _)| *seat == creator) {
            Some((_, times)) => *times += 1,
            None => by.push((creator, 1)),
        }
    }
    Ok(by)
}

/// Has each `(player, count)` create `count` tokens with `what` and `kept`, arriving together as
/// one event (see [CR 608.2f]). Counts for players redirected to the same creator are combined.
///
/// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
pub(super) fn create_each_count<L: Layout>(
    run: &mut Run<'_, '_, L>,
    per_player: &[(Seat, L::Count)],
    what: Copiable<L>,
    kept: Inherited<L>,
    arrival: Arrival,
) -> Result<Bitboard<L::Slot>, Stop> {
    let counters = arrival::counters(run, arrival)?;
    let entry = arrival::entry(arrival, counters);
    let may_stack = entry.counters.is_none();
    let game = run.game();
    let mut by: Vec<(Seat, L::Count)> = Vec::new();
    for &(player, count) in per_player {
        if game.state.has_departures() && !game.state.players().contains(player) {
            continue;
        }
        let creator = crate::replacement::creator(game, player)?;
        match by.iter_mut().find(|(seat, _)| *seat == creator) {
            Some((_, total)) => *total = total.checked_add(count).ok_or(Full::here())?,
            None => by.push((creator, count)),
        }
    }
    let mut each = Vec::with_capacity(by.len());
    for (controller, count) in by {
        if game.state.has_departures() && !game.state.players().contains(controller) {
            continue;
        }
        each.push(replaced(game, controller, &[(what, count, kept)])?);
    }
    Ok(enter_together(
        game,
        &each,
        entry,
        may_stack,
        Hosts::None,
        None,
    )?)
}

/// Creates the tokens `kinds` says for each of `creators`, as many times as it says, entering
/// together as `entry` says but each with the face up and the X of its own kind, then has one
/// `TokensCreated` event follow for each player. `may_stack` says whether several tokens of a kind may be one stack. Each enters
/// attached as `hosts` says.
#[cold]
#[inline(never)]
fn create_together<L: Layout>(
    game: &mut Game<'_, L>,
    creators: &[(Seat, usize)],
    kinds: &[(Copiable<L>, L::Count, Inherited<L>)],
    entry: Entry<L>,
    may_stack: bool,
    hosts: Hosts<'_, L>,
) -> Result<Bitboard<L::Slot>, Full> {
    // Every player's replacement effects are asked about before any token is made.
    let mut each = Vec::new();
    for &(controller, times) in creators {
        // See CR 800.4b: "If a token would be created under the control of a player who has left
        // the game, no token is created."
        if game.state.has_departures() && !game.state.players().contains(controller) {
            continue;
        }
        // What one player creates for several is one event, which each of their replacement
        // effects applies to once (see CR 614.5).
        each.push(if times == 1 {
            replaced(game, controller, kinds)?
        } else {
            replaced(game, controller, &kinds.repeat(times))?
        });
    }
    enter_together(game, &each, entry, may_stack, hosts, None)
}

/// Makes and moves all tokens in `each` onto the battlefield in one batch, then emits one
/// `TokensCreated` event per player.
fn enter_together<L: Layout>(
    game: &mut Game<'_, L>,
    each: &[Created<L>],
    entry: Entry<L>,
    may_stack: bool,
    hosts: Hosts<'_, L>,
    // Where given, gets the tokens of each kind of each creator, in order.
    mut made_of: Option<&mut Vec<Bitboard<L::Slot>>>,
) -> Result<Bitboard<L::Slot>, Full> {
    let (s, t) = (&mut *game.state, game.table);
    let (mut tokens, mut added) = (Bitboard::EMPTY, Bitboard::EMPTY);
    let mut own = Vec::new();
    let mut theirs = Vec::new();
    // Making a token never takes or merges the slot of a permanent that one is to be attached to.
    let kept: Bitboard<L::Slot> = match hosts {
        Hosts::None => Bitboard::EMPTY,
        Hosts::IfMayBe(hosts) | Hosts::Each(hosts) => hosts.iter().copied().collect(),
    };
    for player in each {
        let before = tokens;
        for (place, &(what, count, memory)) in player.kinds.iter().enumerate() {
            let what = what.as_entering(t);
            let hosts = if player.instead[place] {
                Hosts::None
            } else {
                hosts
            };
            let stacks = may_stack && memory.x.is_zero() && matches!(hosts, Hosts::None);
            let used = tokens | kept;
            let by = player.controller;
            let (made, face) = make_kind(s, t, game.sink, by, what, count.to_u64(), stacks, used)?;
            let attach = match (hosts, made.min(|slot| slot)) {
                (Hosts::IfMayBe(hosts), Some(token)) => {
                    let entry = Entry { face, ..entry }.inheriting(memory);
                    attached(s, t, token, entry, hosts[place % hosts.len()])?
                }
                (Hosts::Each(hosts), _) => Some(Attachment::Object(hosts[place % hosts.len()])),
                _ => None,
            };
            own.extend(
                made.one_per_stack()
                    .sorted(|slot| slot)
                    .into_iter()
                    .map(|token| OwnEntry {
                        token,
                        face,
                        inherited: memory,
                        attach,
                        controller: None,
                    }),
            );
            tokens |= made;
            if let Some(made_of) = made_of.as_deref_mut() {
                made_of.push(made);
            }
        }
        if !player.added.is_empty() {
            let used = tokens | kept;
            let beside = make_added(s, t, game.sink, player.controller, &player.added, used)?;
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
    // An Aura token that could not enter attached was never created (see CR 303.4i).
    if !matches!(hosts, Hosts::None) {
        tokens = tokens.filter(|slot| s.object(slot).zone() == Zone::Battlefield);
    }
    for (controller, theirs) in theirs {
        let tokens = theirs & tokens;
        stack::note_created(game, controller, tokens)?;
        game.settle(Event::TokensCreated { controller, tokens })?;
    }
    Ok(tokens)
}

/// What `controller` creates in place of the tokens `kinds` says, once replacement effects have
/// applied to all of them as one event.
fn replaced<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    kinds: &[(Copiable<L>, L::Count, Inherited<L>)],
) -> Result<Created<L>, Full> {
    let mut added = crate::replacement::AddedTokens::<L>::new();
    let mut counts: Vec<_> = (kinds.iter())
        .map(|&(_, count, _)| (count, None::<super::ReadToken>))
        .collect();
    let sum = |counts: &[(L::Count, Option<super::ReadToken>)]| {
        (counts.iter()).try_fold(L::Count::ZERO, |total, &(count, _)| {
            total.checked_add(count).ok_or(Full::here())
        })
    };
    // Asked first, since the numbers may depend on what the tokens are.
    let copied = crate::replacement::copies_instead(game, controller, sum(&counts)?)?;
    let as_kinds = crate::replacement::tokens_of_kinds;
    as_kinds(game, controller, kinds, copied, &mut counts, &mut added)?;
    let instead = (counts.iter())
        .map(|(_, token)| copied.is_some() || token.is_some())
        .collect();
    let mut made = Vec::with_capacity(kinds.len());
    for (&(what, _, kept), (count, token)) in kinds.iter().zip(counts) {
        made.push(match (token, copied) {
            // Each of them is this token instead.
            (Some(token), _) => (
                token.made(game.state, game.table)?,
                count,
                Inherited::NOTHING,
            ),
            // Every one of them is a copy of this instead (see CR 707.2).
            (None, Some(host)) => {
                let what = as_copied(game.table, game.state.copiable_to_copy(host));
                (
                    what,
                    count,
                    inherited(game.table, what, game.state.inherited(game.table, host)),
                )
            }
            (None, None) => (what, count, kept),
        });
    }
    Ok(Created {
        controller,
        kinds: made,
        added,
        instead,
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
    let stacked = may_stack
        && count > 1
        && stack::can_stack(t, &what)
        && !crate::replacement::tokens_enter_as_named_copy(s, t)
        && !crate::replacement::tokens_choose_whom(s, t, controller)?;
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
            reclaim_token_slots(s, t, sink, taken)?;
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

/// Has the object in `slot`, one of several that enter together each in its own way, enter with the face up, what it
/// remembers, the host and the controller of its own kind ([`Sink::kinds`]).
#[cold]
#[inline(never)]
pub(crate) fn enter_as_its_kind<L: Layout>(sink: &Sink<L>, slot: L::Slot, entry: &mut Entry<L>) {
    if let Some(own) = sink.kinds.iter().find(|own| own.token == slot) {
        entry.face = own.face;
        *entry = entry.inheriting(own.inherited);
        entry.attach = own.attach;
        entry.controller = own.controller.or(entry.controller);
    }
}

/// What the copy made in `token`, entering as `entry` says, is attached to as it enters: the
/// permanent in `host` for an Aura, which isn't created if it can't enchant it
/// ([`crate::replacement`]), or for an Equipment that can equip it, as it would exist on the
/// battlefield. Nothing for another Equipment (see CR 301.5e) or any other permanent.
fn attached<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    token: L::Slot,
    entry: Entry<L>,
    host: L::Slot,
) -> Result<Option<Attachment<L::Slot>>, Full> {
    let may = layers::entered(s, t, token, entry, None, |copy| {
        let aura = t.subtypes().has(Subtype::Aura);
        aura.of(copy.derived(token).subtypes) || may_equip_in(copy, t, token, host)
    })?;
    Ok(may.then_some(Attachment::Object(host)))
}

/// A permanent and the tokens that are copies of it.
pub(crate) type CopiesOf<L> = (Permanent<L>, Bitboard<<L as Layout>::Slot>);

/// Creates for each permanent `originals` names a token that's a copy of it (see [CR 707.2]),
/// under the control of the one player `players` names, all in one event. Returns the tokens as
/// the outcome, and for each original the copies of it. A token that a replacement effect adds
/// beside them is a copy of none.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[cold]
#[inline(never)]
pub(crate) fn create_copy_of_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    originals: Objects,
) -> Result<(Outcome<L>, Vec<CopiesOf<L>>), Full> {
    let Some(player) = run.scene().players(players).sole() else {
        return Ok((Outcome::NOTHING, Vec::new()));
    };
    let table = run.game().table;
    // All read before any token is made, so no copy is copied.
    let mut named = run.permanents(originals);
    let (mut of, mut kinds) = (Vec::new(), Vec::new());
    while let Some(original) = run.state().next_permanent(&mut named) {
        let slot = original.slot();
        let what = run.state().copiable(slot);
        let kept = inherited(table, what, run.state().inherited(table, slot));
        let copies = super::of_each(L::Count::ONE, run.state().multiplicity(slot))?;
        of.push(original);
        kinds.push((as_copied(table, what), copies, kept));
    }
    // See CR 800.4b: "If a token would be created under the control of a player who has left
    // the game, no token is created."
    if kinds.is_empty() || (run.state().has_departures() && !run.state().players().contains(player))
    {
        return Ok((Outcome::NOTHING, Vec::new()));
    }
    let game = run.game();
    let creator = crate::replacement::creator(game, player)?;
    let each = [replaced(game, creator, &kinds)?];
    let mut made = Vec::with_capacity(of.len());
    let entry = Entry::default();
    let tokens = enter_together(game, &each, entry, false, Hosts::None, Some(&mut made))?;
    let outcome = super::created(run, tokens)?;
    run.keep_created(outcome.objects);
    Ok((outcome, of.into_iter().zip(made).collect()))
}
