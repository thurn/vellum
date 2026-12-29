//! Tokens ([CR 111]).
//!
//! [CR 111]: https://yawgatog.com/resources/magic-rules/#R111
//!
//! Implements: CR 111, CR 701.7a, CR 707.8a

mod attacking_each;
mod one_of;
mod reading;
mod sized_both;
pub(crate) mod stack;
mod together;

pub(crate) use attacking_each::create_copy_attacking_each;
pub(crate) use one_of::create_copy_of_one;
pub(crate) use reading::ReadToken;
use reading::defined;
pub use reading::predefined;
pub(crate) use sized_both::create_with_size;

pub(crate) use together::enter_as_its_kind;
use together::{Kinds, add_kind, create_each_count, create_for, host_left, make_kind};
pub(crate) use together::{
    create_by_each, create_copies_for_controllers, create_group, create_on_each,
};

use vellum_card::{Amount, Arrival, CostAction, ExceptIx, Objects, Players, TriggerEvent};

use vellum_kernel::Number as _;

use super::arrival;
use crate::PlayerSet;
use crate::additions::{Addition, DefinedStat};
use crate::bitboard::Bitboard;
use crate::card::{CardDef, FaceAbility, FaceIx, Stop};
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
    // Asked first, since the number may depend on what the tokens are.
    let copied = crate::replacement::copies_instead(game, controller, count)?;
    // Every caller creates tokens from an effect, so `by_effect` is true.
    let (count, instead) = crate::replacement::tokens(
        game,
        crate::replacement::Tokens {
            controller,
            count,
            what: &what,
            copied,
            by_effect: true,
        },
        &mut added,
    )?;
    let (s, t) = (&mut *game.state, game.table);
    let mut what = what;
    let mut entry = entry;
    let mut may_stack = may_stack;
    if let Some(host) = copied {
        // The tokens are copies instead (see CR 707.2): with the X or the creator of a token
        // copied, not that of the tokens replaced, and not attached to what those would have been.
        what = as_copied(t, s.copiable(host));
        entry.link = EntryLink::None;
        entry = entry.inheriting(inherited(t, what, s.inherited(host)));
        entry.attach = None;
        may_stack &= entry.x.is_zero();
    }
    if let Some(token) = instead {
        // Its characteristics replace all of theirs, the X of an X/X token's too.
        what = token.made(s, t)?;
        entry.x = L::Count::ZERO;
        entry.link = EntryLink::None;
        entry.attach = None;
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
    create_predefined(run, players, token, count, arrival, link)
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
            EntryLink::Exiled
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
    let creator = if let EntryLink::Creator(creator) = link {
        Some(creator)
    } else {
        None
    };
    Inherited {
        creator,
        ..Inherited::NOTHING
    }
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
        return Ok(Outcome::acted_on(run.state(), tokens));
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
        return Ok(Outcome::acted_on(run.state(), tokens));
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
    Ok(Outcome::acted_on(run.state(), tokens))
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
        return Ok(Outcome::acted_on(run.state(), tokens));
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
    Ok(Outcome::acted_on(run.state(), tokens))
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
    let count = run.scene().amount(Amount::Fixed(1))?;
    let controller = run.resolution().entry.controller();
    let what = defined(run, token)?;
    let (game, _) = run.resolving();
    let what = what
        .with_addition(Addition::defined(
            DefinedStat::Power,
            vellum_kernel::Number::to_i64(power),
        ))?
        .with_addition(Addition::defined(
            DefinedStat::Toughness,
            vellum_kernel::Number::to_i64(toughness),
        ))?;
    let tokens = create(game, controller, what, count, TokenEntry::default())?;
    Ok(Outcome::acted_on(run.state(), tokens))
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

/// Creates one token under `controller`'s control that is a copy of the token in `slot`, as
/// populate does, with the X or the creator the token remembers ([`inherited`]).
pub(crate) fn create_copy_of<L: Layout>(
    game: &mut Game<'_, L>,
    controller: Seat,
    slot: L::Slot,
) -> Result<Bitboard<L::Slot>, Full> {
    let (s, t) = (&*game.state, game.table);
    let what = s.copiable(slot).with_flipped_status(t, false);
    let entry = Entry::default().inheriting(inherited(t, what, s.inherited(slot)));
    let creator = crate::replacement::creator(game, controller)?;
    create_batch(game, creator, what, L::Count::ONE, entry, true)
}

/// The card a resolving ability copies as "this card" where its source was no permanent, as embalm
/// copies the card its cost exiled (see [CR 702.128a]): the card with the ability, which is another
/// than the one that lists the ability where an effect granted it.
///
/// [CR 702.128a]: https://yawgatog.com/resources/magic-rules/#R702128a
fn this_card<L: Layout>(run: &Run<'_, '_, L>) -> Copiable<L> {
    let entry = &run.resolution().entry;
    match (entry.ability(), entry.source()) {
        (Some(FaceAbility::Grant(_)), Some(source)) => run.state().printed_card(source.slot),
        _ => Copiable::of_card(entry.card()),
    }
}

/// [`Effect::CreateCopies`](vellum_card::Effect::CreateCopies): "[Player] creates [count] tokens
/// that are copies of [object]" (see [CR 707.2]): "the copy acquires the copiable values of the
/// original object's characteristics". Once the ability's source or what it triggered on
/// leaves, or the effect moves a target, the copy uses last-known information (see CR 608.2h). An exiled token
/// has ceased to exist ([CR 111.7]) and is copied all the same. A card that an instruction
/// before put into a public zone is copied there (see [CR 400.7j]): "If an effect causes an object
/// to move to a public zone, other parts of that effect can find that object." The outcome is
/// the tokens, which all enter as one event.
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
/// [CR 111.7]: https://yawgatog.com/resources/magic-rules/#R1117
/// [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j
pub(crate) fn create_copies_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    of: Objects,
    count: Amount,
    except: Option<ExceptIx>,
    arrival: Arrival,
) -> Result<Outcome<L>, Stop> {
    // See CR 707.9b: "The final set of values for that characteristic becomes part of the
    // copiable values of the copy." The exception is one the ability's own face lists, and
    // the copy takes it after those of what it copies (see CR 707.9b).
    let table = run.game().table;
    let entry = &run.resolution().entry;
    let addition = except.map(|ix| Addition::listed(table, entry.card(), entry.face(), ix));
    // Its color words read through the text changes of the spell or ability (see CR 612.1).
    let words = run.state().entry_words(entry);
    let excepted = |what: Copiable<L>| match addition {
        Some(addition) => what.with_addition_read(addition, table, &words),
        None => Ok(what),
    };
    let count = run.scene().amount(count)?;
    if count.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let who = run.scene().players(players);
    let mut kinds = Kinds::<L>::default();
    // The permanent they would be attached to has left. An Aura token has nothing to be attached
    // to, so it isn't created (see CR 303.4i). An Equipment enters unattached.
    let without_host = host_left(run, arrival);
    let aura = table.subtypes().has(vellum_card::Subtype::Aura);
    let mut copy = |what: Copiable<L>, copies: L::Count, kept: Inherited<L>| -> Result<(), Full> {
        let kept = inherited(table, what, kept);
        let what = excepted(as_copied(table, what))?;
        if without_host && aura.of(what.subtypes(table)) {
            return Ok(());
        }
        add_kind(&mut kinds, what, copies, kept)
    };
    let mut originals = run.permanents(of);
    if originals.is_empty() && matches!(of, Objects::This) {
        let what = run
            .scene()
            .departed_source_copiable()
            .unwrap_or_else(|| this_card(run));
        copy(what, count, Inherited::NOTHING)?;
    }
    // What the ability triggered on, "that creature" that died or has left since, as it last
    // existed on the battlefield.
    if originals.is_empty() && matches!(of, Objects::TriggeredOn | Objects::TriggeringSpellTarget) {
        if let Some(row) = run.scene().departed_triggered_on_row() {
            let what = row.copiable;
            copy(what, count, Inherited::NOTHING)?;
        } else if of == Objects::TriggeredOn
            && let Some(what) = discarded_triggered_on(run, table)
        {
            copy(what, count, Inherited::NOTHING)?;
        }
    }
    // See CR 608.2h: "the effect uses the object's last known information."
    // If an Aura and its host left together, the Aura was still attached as it left.
    // An Aura that left later for being unattached has no such host.
    if originals.is_empty()
        && of == Objects::AttachedTo
        && let Some(source) = run.scene().subject.of.source
        && !run.state().is_current(source)
        && let Some(host) = run.state().departed_host(source)
    {
        copy(host.copiable, count, Inherited::NOTHING)?;
    }
    let scale_by_stack = !matches!(of, Objects::This | Objects::AttachedTo);
    while let Some(object) = run.state().next_permanent(&mut originals) {
        let what = run.state().copiable(object.slot());
        let copies = if scale_by_stack {
            of_each(count, run.state().multiplicity(object.slot()))?
        } else {
            count
        };
        copy(what, copies, run.state().inherited(object.slot()))?;
    }
    // "The exiled card", which the ability's cost took and which has left exile since, as it last
    // was there (see CR 608.2h).
    if matches!(of, Objects::Paid(CostAction::Exile))
        && let Some(paid) = run.scene().paid_object()
        && !run.state().is_current(paid)
        && let Some(what) = run.state().last_known(paid).map(|row| row.copiable)
    {
        copy(what, count, Inherited::NOTHING)?;
    }
    // The cards an instruction before moved, as "for each creature card exiled this way" names
    // them, are copied where they are now (see CR 400.7j), and so is a card exiled with this
    // object, as "a copy of the exiled card" names it (see CR 607.2a), or by the ability's cost (see
    // CR 608.2k), and each card in exile that
    // a filter accepts, "for each creature card you own in exile with a memory counter on it".
    if matches!(
        of,
        Objects::Those
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::Paid(CostAction::Exile)
            | Objects::All {
                zone: Zone::Exile,
                ..
            }
    ) {
        let cards =
            (run.scene().objects(of)).filter(|slot| !run.state().object(slot).on_battlefield());
        for card in cards.sorted(|card| card) {
            let what = run.state().copiable(card);
            copy(what, count, Inherited::NOTHING)?;
        }
    }
    // The targets this effect has moved, in the order they were chosen.
    for known in run.scene().moved(of) {
        if let Some(what) = known.copiable {
            copy(what, count, known.inherited)?;
        }
    }
    // The permanents that entered together and have left since, as they last existed.
    if matches!(of, Objects::Carried) {
        for (what, x, n) in run.scene().departed_entrants() {
            copy(what, of_each(count, n)?, Inherited::x(x))?;
        }
    }
    let created = create_for(run, who, kinds.as_slice(), arrival)?;
    Ok(Outcome::acted_on(run.state(), created))
}

/// Copiable values of the card a discard trigger is about, read from its card values even if it
/// left the graveyard before resolution, without picking up battlefield copy effects
/// (see CR 707.2; see CR 608.2h).
fn discarded_triggered_on<L: Layout>(
    run: &Run<'_, '_, L>,
    table: &GameTable,
) -> Option<Copiable<L>> {
    let is_discard = run
        .resolution()
        .entry
        .ability_in(table)
        .is_some_and(|ability| {
            matches!(
                ability.trigger().map(|trigger| trigger.event),
                Some(TriggerEvent::Discards | TriggerEvent::DiscardedByOpponent)
            )
        });
    if !is_discard {
        return None;
    }
    let object = run.scene().subject.info.object?;
    Some(run.state().copiable_of_card(object.slot))
}

/// `count` for each of `n` identical tokens.
fn of_each<C: vellum_kernel::UnsignedNumber>(count: C, n: u64) -> Result<C, Full> {
    if n == 1 {
        return Ok(count);
    }
    let total = (count.to_u64().saturating_mul(n)).min(vellum_kernel::stacks::MAX_MULTIPLICITY);
    C::try_from_u64(total).ok_or(Full::here())
}

/// The values a copy takes of an object whose copiable values are `what`: not its flipped
/// status, nor that it is bestowed. Being bestowed is an effect on the permanent and not a
/// copiable value (see [CR 702.103b]): "it becomes an Aura enchantment and gains enchant
/// creature. ... These effects last until the spell or the permanent it becomes ceases to be
/// bestowed". So a token that copies a bestowed Aura is the enchantment creature its card is.
///
/// [CR 702.103b]: https://yawgatog.com/resources/magic-rules/#R702103b
#[allow(
    clippy::disallowed_methods,
    reason = "whether the face is a bestowed one is asked of the values copied"
)]
pub(crate) fn as_copied<L: Layout>(t: &GameTable, what: Copiable<L>) -> Copiable<L> {
    let what = what.with_flipped_status(t, false);
    if what.face(t).is_bestowed() {
        what.turned(t, FaceIx::FRONT)
    } else {
        what
    }
}

/// What a copy of a permanent takes of `remembered`, what the permanent remembers, where the
/// permanent's copiable values are `what`. It takes the X of an X/X token
/// (`Ability::sized_by_x`), whose size its creator defined as a copiable value (see [CR 707.2]):
/// "When copying an object, the copy acquires the copiable values of the original object's
/// characteristics", or that of a planeswalker whose starting loyalty a copy effect set
/// ([`Copiable::starts_with_loyalty_x`]). Any other permanent's X is its spell's, which a copy does
/// not have. It takes the creator of a token whose ability names it (see [CR 201.5a]): "This is
/// also true if the second ability is copied onto a new object."
///
/// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
#[allow(
    clippy::disallowed_methods,
    reason = "whether the copiable values read what the permanent remembers is printed on their face"
)]
pub(crate) fn inherited<L: Layout>(
    t: &GameTable,
    what: Copiable<L>,
    remembered: Inherited<L>,
) -> Inherited<L> {
    let face = what.face(t);
    let sized = (face.abilities.iter()).any(vellum_card::Ability::is_sized_by_x);
    let x = if sized || what.starts_with_loyalty_x(t) {
        remembered.x
    } else {
        L::Count::ZERO
    };
    let creator = (remembered.creator).filter(|_| face.names_creator());
    Inherited { x, creator }
}
