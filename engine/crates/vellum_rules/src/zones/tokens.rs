//! Tokens ([CR 111]).
//!
//! [CR 111]: https://yawgatog.com/resources/magic-rules/#R111
//!
//! Implements: CR 111, CR 701.7a, CR 707.8a

pub(crate) mod answered;
mod attacking_each;
mod copies;
mod linked;
mod one_of;
mod reading;
mod sized_both;
pub(crate) mod stack;
mod together;

pub use stack::can_stack;

pub(crate) use attacking_each::create_copy_attacking_each;
pub(crate) use copies::{as_copied, create_copies_instruction, inherited};
use copies::{of_each, this_card};
pub(crate) use linked::{created, link_to_source, remembers_source};
pub(crate) use one_of::create_copy_of_one;
pub(crate) use reading::ReadToken;
use reading::defined;
pub use reading::predefined;
pub(crate) use sized_both::create_with_size;

pub(crate) use together::enter_as_its_kind;
use together::{Kinds, add_kind, create_each_count, create_for, make_kind};
pub(crate) use together::{
    create_by_each, create_copies_for_controllers, create_copy_of_each, create_group,
    create_of_each, create_on_each, split_each_host, split_hosts,
};

use vellum_card::{Amount, Arrival, Objects, Players};

use vellum_kernel::Number as _;

use super::arrival;
use crate::PlayerSet;
use crate::additions::{Addition, DefinedStat};
use crate::bitboard::Bitboard;
use crate::card::{CardDef, FaceIx, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId};
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement::event::{self, Entry, EntryLink, Event, Reason};
use crate::resolution::Resolution;
use crate::state::{AttackTarget, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::memos::{Inherited, Link};
use vellum_kernel::stacks::TokenMultiplicity as _;

/// Has each of `players` create one of `what`, all in one event (see CR 608.2f). The outcome is
/// the tokens, which the caller records with [`created`].
pub(crate) fn create_one_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: PlayerSet,
    what: Copiable<L>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let one = (what, L::Count::ONE, Inherited::default());
    create_for(run, players, &[one], Arrival::NONE)
}

/// How a token is created.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TokenEntry {
    pub tapped: bool,
    /// Created attacking this player (see CR 508.4): never declared, so no attack triggers.
    pub attacking: Option<Seat>,
}

/// Creates `count` tokens with the copiable values `what` under `controller`'s control: a
/// predefined token's ([`predefined`]), or those of what the tokens copy. Returns the tokens.
///
/// [CR 111.1](https://yawgatog.com/resources/magic-rules/#R1111): "Some effects put tokens onto the
/// battlefield." [CR 111.2]: "The player who creates a token is its owner."
/// See [CR 707.2]: "the copy acquires the copiable values of the original object's characteristics".
///
/// The tokens take free slots from the shared pool (architecture §4.2) and enter as one
/// event; then one `TokensCreated` event follows for "whenever you create one or more".
///
/// [CR 111.2]: https://yawgatog.com/resources/magic-rules/#R1112
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[inline]
pub fn create<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    what: Copiable<L>,
    count: L::Count,
    how: TokenEntry,
) -> Result<Bitboard<L::Slot>, Full> {
    let creator = crate::replacement::creator(game, controller)?;
    create_batch(game, creator, what, count, how.entry(), true)
}

/// Creates `count` tokens with the copiable values `what` under `controller`'s control, each
/// in its own slot, entering as `entry` says: with counters on them, as incubate's Incubator
/// enters (see CR 122.6). Returns the tokens.
pub(crate) fn create_entering<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    what: Copiable<L>,
    count: L::Count,
    entry: Entry<L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let creator = crate::replacement::creator(game, controller)?;
    create_batch(game, creator, what, count, entry, false)
}

impl TokenEntry {
    /// How tokens created so enter the battlefield.
    fn entry<L: Layout>(self) -> Entry<L> {
        Entry {
            tapped: self.tapped,
            attacking: self.attacking.map(AttackTarget::Player),
            ..Entry::default()
        }
    }
}

/// Reclaims duplicate battlefield token slots in `Large` when the shared token pool is full, but
/// merges no token in `keep`: one that the instruction under way still names by its slot.
#[cold]
#[inline(never)]
pub(crate) fn reclaim_token_slots<L: Layout>(
    s: &mut crate::state::State<L>,
    t: &GameTable,
    sink: &mut crate::replacement::event::Sink<L>,
    keep: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if !L::Multiplicity::SUPPORTED || !t.batches() {
        return Ok(());
    }
    crate::continuous::layers::refresh(s, t, sink)?;
    s.coalesce_tokens(|state, slot| {
        if keep.contains(slot) {
            return vellum_kernel::stacks::TokenMerge::None;
        }
        stack::merge_policy(t, &state.copiable(slot))
    });
    Ok(())
}

/// Creates `count` tokens with the copiable values `what`, entering as `entry` says, under the
/// control of `controller`, who creates them once every effect that has another player create them
/// has applied ([`crate::replacement::creator`]).
fn create_batch<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    what: Copiable<L>,
    count: L::Count,
    entry: Entry<L>,
    may_stack: bool,
) -> Result<Bitboard<L::Slot>, Full> {
    // See CR 800.4b: "If a token would be created under the control of a player who has left
    // the game, no token is created."
    if game.state.has_departures() && !game.state.players().contains(controller) {
        return Ok(Bitboard::EMPTY);
    }
    // The tokens of another kind that an effect adds to these ("those tokens plus a 1/1 green
    // Frog creature token").
    let mut added = crate::replacement::AddedTokens::<L>::new();
    // Every caller creates tokens from an effect, so `by_effect` is true.
    let (count, instead) = crate::replacement::tokens(
        game,
        crate::replacement::Tokens {
            controller,
            count,
            what: &what,
            by_effect: true,
        },
        &mut added,
    )?;
    let (s, t) = (&mut *game.state, game.table);
    let mut what = what;
    let mut entry = entry;
    let mut may_stack = may_stack;
    match instead {
        Some(crate::replacement::TokenInstead::Copy(host)) => {
            // The tokens are copies instead (see CR 707.2): with the X or the creator of a token
            // copied, not that of the tokens replaced, and not attached to what those would have
            // been.
            what = as_copied(t, s.copiable_to_copy(host));
            entry.link = EntryLink::None;
            entry = entry.inheriting(inherited(t, what, s.inherited(t, host)));
            entry.attach = None;
            may_stack &= entry.x.is_zero();
        }
        Some(crate::replacement::TokenInstead::Token(token)) => {
            // Its characteristics replace all of theirs, the X of an X/X token's too.
            what = token.made(s, t)?;
            entry.x = L::Count::ZERO;
            entry.link = EntryLink::None;
            entry.attach = None;
        }
        None => {}
    }
    let what = what.as_entering(t);
    let count_u64 = vellum_kernel::UnsignedNumber::to_u64(count);
    let mut tokens = Bitboard::EMPTY;
    // A copy of a double-faced permanent enters with the same face up (CR 707.8a).
    let mut face = FaceIx::FRONT;
    if may_stack
        && count_u64 > 1
        && stack::can_stack(t, &what)
        // Each asks what the card it enters as a copy of asks.
        && !crate::replacement::tokens_enter_as_named_copy(s, t)
        // Each may enter attacking something else.
        && !crate::replacement::tokens_choose_whom(s, t, controller)?
    {
        let slot = if let Some(slot) =
            L::Slot::pool().find(|&slot| s.object(slot).zone() == Zone::Nowhere)
        {
            slot
        } else {
            reclaim_token_slots(s, t, game.sink, Bitboard::EMPTY)?;
            L::Slot::pool()
                .find(|&slot| s.object(slot).zone() == Zone::Nowhere)
                .ok_or(Full::here())?
        };
        tokens.insert(slot);
        face = what.record(t).1;
        s.make_token_stack(t, slot, controller, what, count_u64)?;
    } else {
        let needed = vellum_kernel::UnsignedNumber::to_usize(count);
        if L::Multiplicity::SUPPORTED
            && t.batches()
            && L::Slot::pool()
                .filter(|&slot| s.object(slot).zone() == Zone::Nowhere)
                .take(needed)
                .count()
                < needed
        {
            reclaim_token_slots(s, t, game.sink, Bitboard::EMPTY)?;
        }
        let mut free = L::Slot::pool().filter(|&slot| s.object(slot).zone() == Zone::Nowhere);
        for _ in 0..needed {
            let slot = free.next().ok_or(Full::here())?;
            tokens.insert(slot);
        }
        // Each token is made in its own slot, with no event; they enter together below, in the
        // batch's order. They are the first `count` free slots of the pool, so the walk stops at
        // the last of them rather than looking at every slot of the pool.
        let made = L::Slot::pool().filter(|&slot| tokens.contains(slot));
        for slot in made.take(needed) {
            face = s.make_token(t, slot, controller, what)?;
        }
    }
    let entry = Entry { face, ..entry };
    let (to, reason) = (Zone::Battlefield, Reason::Created);
    if !added.is_empty() {
        game.sink.added = make_added(s, t, game.sink, controller, &added, tokens)?;
        tokens |= game.sink.added;
    }
    let moved = event::move_batch(s, t, game.sink, tokens, to, reason, entry);
    game.sink.added = Bitboard::EMPTY;
    moved?;
    // An Aura token that could not enter attached was never created (see CR 303.4i), and neither
    // was a copy of an Aura with nothing to enchant, whose slot is still in no zone.
    let tokens = if entry.attach.is_some() {
        tokens.filter(|slot| s.object(slot).zone() == Zone::Battlefield)
    } else {
        tokens.filter(|slot| s.object(slot).zone() != Zone::Nowhere)
    };
    stack::note_created(game, controller, tokens)?;
    game.settle(Event::TokensCreated { controller, tokens })?;
    Ok(tokens)
}

/// Makes the tokens that replacement effects add to `beside`, the tokens an effect creates, each
/// kind in its count and in slots of their own. They enter with the others, as one event: "those
/// tokens plus a 1/1 green Frog creature token are created instead" (see [CR 614.1a]): "Effects
/// that use the word “instead” are replacement effects." Returns them.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[cold]
#[inline(never)]
fn make_added<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut event::Sink<L>,
    controller: Seat,
    added: &[(ReadToken, L::Count)],
    beside: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut made = Bitboard::EMPTY;
    for &(token, count) in added {
        let what = token.made(s, t)?;
        let count = vellum_kernel::UnsignedNumber::to_u64(count);
        let taken = beside | made;
        made |= make_kind(s, t, sink, controller, what, count, true, taken)?.0;
    }
    Ok(made)
}

/// Creates `count` tokens with the copiable values `what` under `controller`'s control, tapped and
/// attacking one of `defending`, or a planeswalker or battle of theirs, as their controller
/// chooses ([`arrival::plan`], see CR 508.4). Returns the tokens.
pub fn create_attacking<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    controller: Seat,
    what: Copiable<L>,
    count: L::Count,
    defending: PlayerSet,
) -> Result<Bitboard<L::Slot>, Stop> {
    let arrival = Arrival::attacking(Players::EachOpponent);
    arrival::arrive(
        game,
        resolution,
        controller,
        (arrival, Default::default()),
        defending,
        |game, creator, entry, stack| create_batch(game, creator, what, count, entry, stack),
    )
}

/// [`Effect::CreateTokens`](vellum_card::Effect::CreateTokens): "[Player] creates [count] [token]
/// tokens" ([CR 701.7a]): "To create one or more tokens with certain characteristics, put the
/// specified number of tokens with the specified characteristics onto the battlefield." They
/// arrive tapped, attacking or with counters as `arrival` says ([`arrival::arrive`]). The
/// outcome is the tokens.
///
/// [CR 701.7a]: https://yawgatog.com/resources/magic-rules/#R7017a
pub(crate) fn create_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    token: &'static CardDef,
    count: Amount,
    arrival: Arrival,
) -> Result<Outcome<L>, Stop> {
    let link = entry_link(run, token);
    let outcome = create_predefined(run, players, token, count, arrival, link)?;
    run.keep_created(outcome.objects);
    Ok(outcome)
}

/// What an ability of `token` is linked to as the resolving ability creates it. A token that takes
/// abilities from "the exiled cards" is exiled with those its ability's cost exiled, as it enters,
/// so that its enters abilities among them trigger (see CR 607.2a). One whose own ability names
/// what created it remembers the source of the ability creating it, even one that has left (see
/// CR 201.5a).
fn entry_link<L: Layout>(run: &mut Run<'_, '_, L>, token: &'static CardDef) -> EntryLink<L> {
    let table = run.game().table;
    let kind: fn(Link<L>) -> EntryLink<L> =
        if table.can(Capability::LendsTriggers) && token.lends_exiled_with() {
            EntryLink::Shared
        } else if table.can(Capability::NamesCreator) && token.names_creator() {
            EntryLink::Creator
        } else {
            |_| EntryLink::None
        };
    let source = run.resolution().entry.source();
    source.map_or(EntryLink::None, |source| kind(Link::to(source)))
}

/// What a token whose ability is linked to `link` remembers of what created it.
fn creator_kept<L: Layout>(link: EntryLink<L>) -> Inherited<L> {
    let mut kept = Inherited::NOTHING;
    match link {
        EntryLink::Creator(creator) => kept.creator = Some(creator),
        EntryLink::Shared(exiled) => kept.exiled = Some(exiled),
        EntryLink::None | EntryLink::Exiled(_) => {}
    }
    kept
}

/// [`create_instruction`] with the object an ability of the tokens is linked to, if any.
fn create_predefined<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    token: &'static CardDef,
    count: Amount,
    arrival: Arrival,
    link: EntryLink<L>,
) -> Result<Outcome<L>, Stop> {
    if players.is_each()
        && matches!(count, Amount::ThoseOf(Players::ThatPlayer))
        && arrival.attacking.is_none()
    {
        let who = run.scene().players(players);
        let what = defined(run, token)?;
        let kept = creator_kept(link);
        let mut per_player = Vec::new();
        for player in run.state().players_in_turn_order(who) {
            let outer = run.as_that_player(Some(player));
            let n = run.scene().amount(count);
            run.as_that_player(outer);
            let n = n?;
            if !n.is_zero() {
                per_player.push((player, n));
            }
        }
        if per_player.is_empty() {
            return Ok(Outcome::NOTHING);
        }
        let tokens = create_each_count(run, &per_player, what, kept, arrival)?;
        return Ok(created(run, tokens)?);
    }
    let count = run.scene().amount(count)?;
    if count.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let defending = attacked_players(run, arrival);
    let who = run.scene().players(players);
    if who.sole().is_none() && arrival.attacking.is_none() {
        let what = defined(run, token)?;
        let kept = creator_kept(link);
        let tokens = create_for(run, who, &[(what, count, kept)], arrival)?;
        return Ok(created(run, tokens)?);
    }
    let arrival = (arrival, arrival::counters(run, arrival)?);
    let what = defined(run, token)?;
    let mut tokens = Bitboard::EMPTY;
    for player in run.state().players_in_turn_order(who) {
        let (game, resolution) = run.resolving();
        tokens |= arrival::arrive(
            game,
            resolution,
            player,
            arrival,
            defending,
            |game, creator, entry, may_stack| {
                let entry = Entry { link, ..entry };
                create_batch(game, creator, what, count, entry, may_stack)
            },
        )?;
    }
    Ok(created(run, tokens)?)
}

/// The players that permanents arriving as `arrival` says may attack, or none
/// ([`arrival::defending`]).
fn attacked_players<L: Layout>(run: &mut Run<'_, '_, L>, arrival: Arrival) -> PlayerSet {
    (arrival.attacking).map_or(PlayerSet::NOBODY, |how| arrival::defending(run, how))
}

/// [`Effect::CreateSizedTokens`](vellum_card::Effect::CreateSizedTokens): "[Player] creates
/// [count] X/X [token] tokens, where X is [size]". The size is read once, as the instruction
/// begins, and each token remembers it as its X, which its characteristic-defining ability
/// makes its power and toughness (see [CR 111.3]): "The spell or ability that creates a token
/// may define the values of any number of characteristics for the token." The outcome is the
/// tokens.
///
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
pub(crate) fn create_sized_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    sized: &vellum_card::SizedTokens,
    arrival: Arrival,
) -> Result<Outcome<L>, Stop> {
    let what = defined(run, sized.token)?;
    create_sized_as(run, sized, arrival, what)
}

/// [`Bring::SizedTokensOfChosen`](vellum_card::Bring::SizedTokensOfChosen): [`create_sized_instruction`]
/// of a token with the color and the creature type that the ability's source chose as it entered,
/// read once, as the source last was if it has left (see [CR 608.2h]). They are copiable values of
/// the token (see [CR 111.3]). A source that chose nothing gives it neither.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
#[cold]
#[inline(never)]
pub(crate) fn create_sized_of_chosen<L: Layout>(
    run: &mut Run<'_, '_, L>,
    sized: &vellum_card::SizedTokens,
) -> Result<Outcome<L>, Stop> {
    let source = run.resolution().source();
    let chosen = source
        .and_then(|source| {
            (run.state()).chosen_by(source, vellum_card::ChosenKind::ColorAndCreatureType)
        })
        .and_then(vellum_kernel::chosen::ChosenValue::color_and_creature_type);
    let mut what = predefined(run.game().table, sized.token);
    if let Some((color, creature_type)) = chosen {
        what = what.with_addition(Addition::chosen(color, creature_type))?;
    }
    create_sized_as(run, sized, Arrival::NONE, what)
}

/// [`create_sized_instruction`] of tokens with the copiable values `what`.
fn create_sized_as<L: Layout>(
    run: &mut Run<'_, '_, L>,
    sized: &vellum_card::SizedTokens,
    arrival: Arrival,
    what: Copiable<L>,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(sized.count)?;
    if count.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let size = run.scene().amount(sized.size)?;
    // The size defines the ability's X from here on, as in "It deals X damage to you" (see
    // CR 107.3i): "all instances of X on an object have the same value at any given time".
    if sized.size != vellum_card::Amount::X {
        run.keep_paid_x(size);
    }
    let defending = attacked_players(run, arrival);
    let who = run.scene().players(sized.player);
    if who.sole().is_none() && arrival.attacking.is_none() {
        let tokens = create_for(run, who, &[(what, count, Inherited::x(size))], arrival)?;
        return Ok(created(run, tokens)?);
    }
    let arrival = (arrival, arrival::counters(run, arrival)?);
    let mut tokens = Bitboard::EMPTY;
    for player in run.state().players_in_turn_order(who) {
        let (game, resolution) = run.resolving();
        tokens |= arrival::arrive(
            game,
            resolution,
            player,
            arrival,
            defending,
            |game, creator, entry, may_stack| {
                let entry = Entry { x: size, ..entry };
                let may_stack = may_stack && size.is_zero();
                create_batch(game, creator, what, count, entry, may_stack)
            },
        )?;
    }
    Ok(created(run, tokens)?)
}

/// [`Bring::TokenWithStats`](vellum_card::Bring::TokenWithStats): a token whose power and
/// toughness are those of the card `from` names, as it last was where an instruction before moved
/// it from (see [CR 608.2h]): "the effect uses the object's last known information." Both are
/// copiable values of the token (see [CR 111.3]), so a copy of it has them. The outcome is the
/// token.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
#[cold]
#[inline(never)]
pub(crate) fn create_with_stats<L: Layout>(
    run: &mut Run<'_, '_, L>,
    token: &'static CardDef,
    from: Objects,
) -> Result<Outcome<L>, Stop> {
    let moved = (run.scene().moved(from).next()).map(|known| (known.power, known.toughness));
    let (power, toughness) = if let Some(moved) = moved {
        moved
    } else {
        // Nothing moved the card, so it is read where it still is.
        let cards = run.scene().objects(from);
        let Some(&card) = run.in_game_order(cards)?.iter().next() else {
            return Ok(Outcome::NOTHING);
        };
        let table = run.game().table;
        let s = run.state();
        (s.power(table, card), s.toughness(table, card))
    };
    // Off-battlefield power and toughness queries saturate at `L::Pt`'s bounds in `Small`
    // (`i8`), so hitting either extreme stalls into `Large` to read the unsaturating value.
    if power == L::Pt::MAX
        || power == L::Pt::MIN
        || toughness == L::Pt::MAX
        || toughness == L::Pt::MIN
    {
        return Err(Full::here().into());
    }
    let count = run.scene().amount(Amount::Fixed(1))?;
    let controller = run.resolution().entry.controller();
    let what = defined(run, token)?;
    let (game, _) = run.resolving();
    let what = what
        .with_addition(Addition::defined(
            DefinedStat::Power,
            vellum_kernel::Number::to_i64(power),
        )?)?
        .with_addition(Addition::defined(
            DefinedStat::Toughness,
            vellum_kernel::Number::to_i64(toughness),
        )?)?;
    let tokens = create(game, controller, what, count, TokenEntry::default())?;
    Ok(created(run, tokens)?)
}

/// [`Effect::CreateTokensWithCounters`](vellum_card::Effect::CreateTokensWithCounters): "[Player]
/// creates [count] [token] tokens, then puts [counters] [kind] counters on each of them". Both
/// numbers are read before anything is created, since the tokens become the outcome that a
/// number of "that many" reads (see CR 608.2h). The tokens enter without the counters. The
/// outcome is the tokens.
#[cold]
#[inline(never)]
pub(crate) fn create_countered<L: Layout>(
    run: &mut Run<'_, '_, L>,
    made: &vellum_card::CounteredTokens,
) -> Result<Outcome<L>, Stop> {
    let counters = run.scene().amount(made.counters)?;
    let created = create_instruction(run, made.player, made.token, made.count, Arrival::NONE)?;
    if counters.is_zero() {
        return Ok(created);
    }
    let tokens: Vec<Option<L::Slot>> = (run.in_game_order(created.objects)?.iter())
        .map(|&slot| Some(slot))
        .collect();
    super::counters::add_picked(run, &tokens, made.kind, counters)?;
    Ok(created)
}

/// [`Effect::CreateTokensAttachedToPlayer`](vellum_card::Effect::CreateTokensAttachedToPlayer):
/// creates `amount` tokens of `token` under `controller`'s control attached to `attached_to`.
/// If the Aura token cannot legally enchant that player, it is not created (see CR 303.4i).
#[cold]
#[inline(never)]
pub(crate) fn create_attached_to_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    controller: Players,
    token: &'static CardDef,
    amount: Amount,
    attached_to: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(target) = run.one(attached_to) else {
        return Ok(Outcome::NOTHING);
    };
    if !run.state().players().contains(target) {
        return Ok(Outcome::NOTHING);
    }
    let created = create_instruction(run, controller, token, amount, Arrival::NONE)?;
    if created.objects.is_empty() {
        return Ok(created);
    }
    let slots: Vec<L::Slot> = run
        .in_game_order(created.objects)?
        .iter()
        .copied()
        .collect();
    let game = run.game();
    let mut moved = false;
    let mut kept = Bitboard::EMPTY;
    for slot in slots {
        let can = crate::actions::attach::may_enchant_player(game.state, game.table, slot, target);
        if can && let Some(attachment) = game.state.permanent_at(slot) {
            game.state.attach_to_player(attachment, target);
            kept.insert(slot);
            moved = true;
        }
    }
    if moved {
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
        crate::continuous::bound::settle_unmatched(game.state, game.table, game.sink)?;
    }
    Ok(Outcome::acted_on(game.state, kept))
}

/// Creates `count` tokens with the copiable values `what`, each remembering `x` as the X its
/// characteristic-defining ability reads (`Ability::sized_by_x`). With no X, the tokens are
/// created as any are.
pub(crate) fn create_sized<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    what: Copiable<L>,
    count: L::Count,
    x: L::Count,
) -> Result<Bitboard<L::Slot>, Full> {
    let entry = Entry {
        x,
        ..Entry::default()
    };
    let creator = crate::replacement::creator(game, controller)?;
    create_batch(game, creator, what, count, entry, x.is_zero())
}

/// Creates one token that `player` creates, a copy of the token in `slot`, as populate does, with
/// the X or the creator the token remembers ([`inherited`]), arriving as `arrival` says
/// ([`arrival::arrive`]).
pub(crate) fn create_copy_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    slot: L::Slot,
    arrival: Arrival,
) -> Result<Bitboard<L::Slot>, Stop> {
    let t = run.game().table;
    let s = run.state();
    let what = s.copiable_to_copy(slot).with_flipped_status(t, false);
    let kept = inherited(t, what, s.inherited(t, slot));
    let counters = arrival::counters(run, arrival)?;
    let defending = attacked_players(run, arrival);
    let (game, resolution) = run.resolving();
    arrival::arrive(
        game,
        resolution,
        player,
        (arrival, counters),
        defending,
        |game, creator, entry, may_stack| {
            let entry = entry.inheriting(kept);
            create_batch(game, creator, what, L::Count::ONE, entry, may_stack)
        },
    )
}
