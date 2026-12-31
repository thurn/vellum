//! Discard ([CR 701.9](https://yawgatog.com/resources/magic-rules/#R7019)).
//!
//! Implements: CR 701.9

use vellum_card::{Amount, Condition, Effect, Filter, Objects, Players};

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason};
use crate::resolution::Resolution;
use crate::state::{State, Zone, ZoneKey};
use crate::zones;
use vellum_kernel::UnsignedNumber;
use vellum_kernel::filter::same_name;
use vellum_kernel::reference::{CardIn, Hand};

/// Runs `moving`, moves that discard cards or that destroy or sacrifice permanents, with `by` as the player whose resolving spell or
/// ability causes them ([`Sink::moved_by`]): "a spell or ability an opponent controls causes
/// you to discard this card". A payment made as a spell or ability resolves is caused by it too.
///
/// [`Sink::moved_by`]: event::Sink::moved_by
#[inline]
pub(crate) fn caused_by<L: Layout, T>(
    game: &mut Game<'_, L>,
    by: Seat,
    moving: impl FnOnce(&mut Game<'_, L>) -> T,
) -> T {
    let before = game.sink.moved_by.replace(by);
    let result = moving(game);
    game.sink.moved_by = before;
    result
}

/// Runs `paying`, in which the discards of `cards` pay a cost as a spell or ability resolves
/// (see [CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)), as a discard that
/// avoids an effect or one that an optional instruction asks for does. The spell or ability still
/// causes them ([`Sink::moved_by`]), but they are no effect's ([`Sink::paying`]).
///
/// [`Sink::moved_by`]: event::Sink::moved_by
/// [`Sink::paying`]: event::Sink::paying
#[inline]
pub(crate) fn as_cost<L: Layout, T>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    paying: impl FnOnce(&mut Game<'_, L>) -> T,
) -> T {
    let before = game.sink.paying;
    game.sink.paying = before | cards;
    let result = paying(game);
    game.sink.paying = before;
    result
}

/// [`as_cost`] for a payment made through the run of the instructions.
#[inline]
pub(crate) fn run_as_cost<L: Layout, T>(
    run: &mut Run<'_, '_, L>,
    cards: Bitboard<L::Slot>,
    paying: impl FnOnce(&mut Run<'_, '_, L>) -> T,
) -> T {
    let before = run.game().sink.paying;
    run.game().sink.paying = before | cards;
    let result = paying(run);
    run.game().sink.paying = before;
    result
}

/// Whether `effect` is a discard that the instruction after it, `next`, makes a cost
/// (see [CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "[Do something]. If [a
/// player] [does, doesn't, or can't], [effect]." Or "[A player] may [do something]. If [that
/// player] [does, doesn't, or can't], [effect]." "The action [do something] is a cost, paid when
/// the spell or ability resolves." A discard that no such clause follows is the effect's.
pub(crate) fn pays_for_next(effect: &Effect, next: Option<&Effect>) -> bool {
    let Some(Effect::If { condition, .. }) = next else {
        return false;
    };
    let effect = if let Effect::May { effect, .. } = effect {
        effect
    } else {
        effect
    };
    matches!(
        effect,
        Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
    ) && asks_whether_done(condition)
}

/// Whether `condition` asks "if [a player] does", alone, negated or among others.
fn asks_whether_done(condition: &Condition) -> bool {
    if let Condition::Not(inner) = condition {
        return asks_whether_done(inner);
    }
    if let Condition::All(parts) = condition {
        return parts.iter().any(asks_whether_done);
    }
    matches!(condition, Condition::Did)
}

/// Discards a card from its owner's hand
/// ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)): "To discard a card,
/// move it from its owner's hand to that player's graveyard." One that has left the hand since
/// is not discarded (see CR 400.7).
#[inline]
pub fn discard<L: Layout>(game: &mut Game<'_, L>, card: CardIn<Hand, L>) -> Result<(), Full> {
    // In a game whose players share a graveyard, a discarded card has no owner once it is
    // there, so the move names its discarder for the discard triggers to read. A card with no
    // owner is in a shared zone, so it has left the hand and is not discarded.
    let Some(discarder) = game.state.object(card.slot()).owner() else {
        return Ok(());
    };
    zones::move_to_by(
        game,
        discarder,
        card.into(),
        Zone::Graveyard,
        Reason::Discard,
    )
}

/// Has each card of a discard that reached a graveyard remember who discarded it this turn, for
/// mayhem to ask (see CR 702.187b). `discarded` are the cards that went from a hand to a
/// graveyard: one that a replacement effect sent elsewhere, as madness does into exile, is not
/// among them and remembers nothing. `putters` names the discarder of each card in a game whose
/// players share a graveyard, where the card has no owner any more; in any other game a card's
/// discarder is its owner. Out of line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
pub(crate) fn remember<L: Layout>(
    s: &mut State<L>,
    discarded: impl Iterator<Item = L::Slot>,
    putters: Option<&[(L::Slot, Seat)]>,
) -> Result<(), Full> {
    for slot in discarded {
        let by = match putters {
            Some(putters) => (putters.iter()).find_map(|&(card, by)| (card == slot).then_some(by)),
            None => s.object(slot).owner(),
        };
        if let Some(by) = by {
            s.remember_discarded(slot, by)?;
        }
    }
    Ok(())
}

/// `player` discards `n` cards of their choice, or their whole hand if it has fewer
/// ([CR 701.9b](https://yawgatog.com/resources/magic-rules/#R7019b)): "By default, effects
/// that cause a player to discard a card allow the affected player to choose which card to
/// discard." One pick for each: the picks of one prompt, which says at each how many are
/// still to discard. Returns the cards, in the graveyard.
pub fn discard_cards<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    if crate::continuous::rule_change::cant_cause_discard(
        game.state,
        game.table,
        player,
        resolution.controller(),
    ) {
        return Ok(Bitboard::EMPTY);
    }
    let mut discarded = Bitboard::EMPTY;
    if n > 1 && crate::replacement::replaces_discards(game.table) {
        discarded = chosen_together(game, resolution, player, n)?;
    } else {
        // Moving each card as it is picked comes to the same as moving them together: nothing
        // acts between the picks, and no card that is discarded changes the next pick.
        for remaining in (1..=n).rev() {
            // A token returned to the hand is no card to discard.
            let hand = game.state.cards_in(player, Hand).slots();
            if hand.is_empty() {
                break;
            }
            let left = u16::try_from(remaining.min(game.state.unstacked(hand).count()))
                .unwrap_or(u16::MAX);
            let Some(card) = discard_of(game, resolution, player, hand, left)? else {
                break;
            };
            discarded.insert(card);
        }
    }
    if !discarded.is_empty()
        && game
            .table
            .listens_anywhere()
            .hears(event::EventKind::DiscardBatch)
    {
        crate::stack::trigger::discard_batch(
            game.state,
            game.table,
            player,
            Some(resolution.controller()),
            discarded,
        )?;
    }
    Ok(discarded)
}

/// [`discard_cards`] in a game with a card that may change where a discarded card goes: the
/// player picks all the cards, and then they are discarded at once, so that several cards put
/// onto the battlefield enter together, none is there while the next is picked, and several put
/// into a library are arranged together. Returns the cards.
#[cold]
#[inline(never)]
fn chosen_together<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    let chosen = choose_cards(game, resolution, player, n, Bitboard::EMPTY)?;
    if !chosen.is_empty() {
        caused_by(game, resolution.controller(), |game| {
            zones::move_all_by(game, player, chosen, Zone::Graveyard, Reason::Discard)
        })?;
    }
    Ok(chosen)
}

/// `player` discards one of `cards`, cards in their hand, of their choice (CR 701.9b), as
/// when told to discard a card of some kind. Returns the card discarded, or `None` when there
/// is none to discard.
pub fn discard_one_of<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<Option<L::Slot>, Stop> {
    if cards.is_empty()
        || crate::continuous::rule_change::cant_cause_discard(
            game.state,
            game.table,
            player,
            resolution.controller(),
        )
    {
        return Ok(None);
    }
    let card = choose_one_of(game, resolution, player, cards)?;
    discard_chosen(game, resolution, player, card)?;
    Ok(Some(card))
}

/// Has `player` choose the one of `cards`, cards in their hand, that they will discard.
pub(crate) fn choose_one_of<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<L::Slot, Stop> {
    debug_assert!((cards & !game.state.zone(ZoneKey::Of(player, Zone::Hand))).is_empty());
    let prompt = Prompt::new(Purpose::Discard).most(1);
    choices::pick_shown(game, resolution, player, cards, prompt)
}

/// `player` discards `card`, which they chose from their hand ([`choose_one_of`]).
pub(crate) fn discard_chosen<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    player: Seat,
    card: L::Slot,
) -> Result<(), Full> {
    discard_picked(game, resolution.controller(), card)?;
    crate::stack::trigger::discard_batch_of_one(
        game.state,
        game.table,
        player,
        Some(resolution.controller()),
        card,
    )
}

/// One discard of `left` still to make, among `cards`.
fn discard_of<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    left: u16,
) -> Result<Option<L::Slot>, Stop> {
    debug_assert!((cards & !game.state.zone(ZoneKey::Of(player, Zone::Hand))).is_empty());
    if cards.is_empty() {
        return Ok(None);
    }
    let prompt = Prompt::new(Purpose::Discard).most(left);
    let slot = choices::pick_shown(game, resolution, player, cards, prompt)?;
    discard_picked(game, resolution.controller(), slot)?;
    Ok(Some(slot))
}

/// Discards the card in `slot`, which a player picked for the resolving spell or ability of `by`.
fn discard_picked<L: Layout>(game: &mut Game<'_, L>, by: Seat, slot: L::Slot) -> Result<(), Full> {
    // A token that has left the battlefield can't move to another zone (see CR 111.8), so one
    // picked from a hand stays there.
    if let Some(card) = game.state.card_in(game.state.object_ref(slot), Hand) {
        caused_by(game, by, |game| discard(game, card))?;
    }
    Ok(())
}

/// The player may discard a card of their choice (CR 701.9b). Both decisions name the
/// same hand so the client can offer the card choices and Decline on one screen.
pub(crate) fn optional_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
) -> Result<Outcome<L>, Stop> {
    if crate::continuous::rule_change::cant_cause_discard(
        run.state(),
        run.scene().t,
        player,
        run.you(),
    ) {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let hand = game.state.cards_in(player, Hand).slots();
    let prompt = Prompt::new(Purpose::Discard).most(1);
    let Some(slot) = choices::may_pick(game, resolution, player, hand, prompt)? else {
        return Ok(Outcome::NOTHING);
    };
    discard_picked(game, resolution.controller(), slot)?;
    crate::stack::trigger::discard_batch_of_one(
        game.state,
        game.table,
        player,
        Some(resolution.controller()),
        slot,
    )?;
    Ok(Outcome::acted_on(game.state, [slot].into_iter().collect()))
}

/// [`Effect::Discard`](vellum_card::Effect::Discard): "[Player] discards [count] cards", each
/// of their choice (CR 701.9b), or their whole hand if it has fewer
/// (see [CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)). The outcome is the cards
/// discarded. Of "each opponent" or "each player", those with no card in hand are kept as the
/// players who can't ([`Players::Unable`]).
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    run.noting_discards(|run| move_cards(run, players, count))
}

fn move_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    // Discarding the whole hand requires no choice. Move all the cards together
    // (see CR 701.9a), even in a layout that can hold more than 255 cards.
    if players == Players::You
        && matches!(count, Amount::Count(cards) if *cards == vellum_card::prelude::hand_of(&Players::You))
    {
        let cards = run
            .scene()
            .objects(vellum_card::prelude::hand_of(&Players::You));
        let you = run.you();
        let game = run.game();
        caused_by(game, you, |game| {
            let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
            let (to, reason, entry) = (Zone::Graveyard, Reason::Discard, Entry::default());
            event::move_batch_by(s, t, sink, you, cards, to, reason, entry)
        })?;
        let (s, t) = (&mut *game.state, game.table);
        if !cards.is_empty() && t.listens_anywhere().hears(event::EventKind::DiscardBatch) {
            crate::stack::trigger::discard_batch(s, t, you, Some(you), cards)?;
        }
        let mut outcome = Outcome::acted_on(run.state(), cards);
        // An empty hand can be discarded, so "you may discard your hand. If you do, draw three
        // cards" draws for a player with no cards in hand. No rule states this directly: the
        // instruction asks for every card in the hand, and all of none have been discarded.
        outcome.did = true;
        return Ok(outcome);
    }
    // Every count is read before anyone discards.
    let mut counts = [0; Seat::MAX];
    for player in run.in_turn_order(players) {
        counts[player as usize] = count_of(run, players, player, count)?;
    }
    // Whoever has no card to discard, for "each opponent who can't".
    if players.is_each() {
        let mut unable = PlayerSet::NOBODY;
        for player in run.in_turn_order(players) {
            if counts[player as usize] > 0
                && (run.state().cards_in(player, Hand).slots().is_empty()
                    || crate::continuous::rule_change::cant_cause_discard(
                        run.state(),
                        run.scene().t,
                        player,
                        run.you(),
                    ))
            {
                unable.insert(player);
            }
        }
        run.keep_unable(unable);
    }
    if matches!(
        players,
        Players::EachPlayer
            | Players::EachOpponent
            | Players::EachOther(_)
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
    ) && run.in_turn_order(players).nth(1).is_some()
    {
        return together(run, players, &counts);
    }
    let mut discarded = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        discarded |= discard_cards(game, resolution, player, counts[player as usize])?;
    }
    Ok(Outcome::acted_on(run.state(), discarded))
}

/// How many cards `player`, one of `players`, is told to discard. Each of a group
/// ([`Players::is_each`]) is "that player" in the count: "each player discards half the cards in
/// their hand". Of any other players, "that player" is still the one the ability is about.
pub(crate) fn count_of<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    player: Seat,
    count: Amount,
) -> Result<u32, Full> {
    if players.is_each() {
        run.count_for(player, count)
    } else {
        run.scene().count_amount(count)
    }
}

/// Several players each discard their number of `counts`, cards of their choice, or their whole
/// hand if it has fewer: they choose in turn order, and then all the cards are discarded at once
/// (see [CR 101.4]): "If multiple players would make choices and/or take actions at the same time, the active player (the
/// player whose turn it is) makes any choices required, then the next player in turn order (usually
/// the player seated to the active player's left) makes any choices required, followed by the
/// remaining nonactive players in turn order. Then the actions happen simultaneously."
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
#[cold]
#[inline(never)]
fn together<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    counts: &[u32; Seat::MAX],
) -> Result<Outcome<L>, Stop> {
    let mut chosen = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        if crate::continuous::rule_change::cant_cause_discard(
            run.state(),
            run.scene().t,
            player,
            run.you(),
        ) {
            continue;
        }
        let (game, resolution) = run.resolving();
        chosen |= choose_cards(game, resolution, player, counts[player as usize], chosen)?;
    }
    discard_batch(run, chosen)
}

/// Has `player` choose the `n` cards they will discard, none of them in `except`, or all the
/// others of their hand if there are fewer, without discarding them yet.
pub(crate) fn choose_cards<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
    except: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut hand = game.state.cards_in(player, Hand).slots() & !except;
    let mut chosen = Bitboard::EMPTY;
    for remaining in (1..=n.min(game.state.unstacked(hand).count())).rev() {
        let left = u16::try_from(remaining).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::Discard).most(left);
        let slot = choices::pick_shown(game, resolution, player, hand, prompt)?;
        hand.remove(slot);
        chosen.insert(slot);
    }
    Ok(chosen)
}

/// The owners discard the named cards from their hands (CR 701.9a).
#[cold]
#[inline(never)]
pub(crate) fn named_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Stop> {
    run.noting_discards(|run| named_move_cards(run, cards))
}

fn named_move_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
) -> Result<Outcome<L>, Stop> {
    let state = run.state();
    let table = run.scene().t;
    let you = run.you();
    let cards = run.scene().objects(cards) & state.in_zone(Zone::Hand);
    let discarded = cards.filter(|slot| {
        state.card_in(state.object_ref(slot), Hand).is_some()
            && state.object(slot).owner().is_none_or(|owner| {
                !crate::continuous::rule_change::cant_cause_discard(state, table, owner, you)
            })
    });
    discard_batch(run, discarded)
}

/// The player may discard up to the given number of cards of their choice (CR 701.9b).
/// Each pick can end the selection. The chosen cards are discarded together (CR 701.9a).
#[cold]
#[inline(never)]
pub(crate) fn up_to_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    run.noting_discards(|run| up_to_move_cards(run, players, count))
}

fn up_to_move_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    if count == 0 {
        return Ok(Outcome::NOTHING);
    }
    let mut chosen = Bitboard::EMPTY;
    // See CR 101.4: the players make their choices in turn order, then "the actions happen
    // simultaneously."
    for player in run.in_turn_order(players) {
        if crate::continuous::rule_change::cant_cause_discard(
            run.state(),
            run.scene().t,
            player,
            run.you(),
        ) {
            continue;
        }
        let (game, resolution) = run.resolving();
        let hand = game.state.cards_in(player, Hand).slots();
        let limit = count.min(game.state.unstacked(hand).count());
        let shown = u16::try_from(limit).unwrap_or(u16::MAX);
        let prompt = Prompt::new(Purpose::Discard).count(shown).most(shown);
        chosen |= choices::pick_up_to(game, resolution, player, hand, 0, limit, prompt)?;
    }
    discard_batch(run, chosen)
}

/// Discards an ordered sample of the player's hand without replacement
/// ([CR 701.9b]): "Some effects, however, require a random discard or allow another
/// player to choose which card is discarded." All selected cards move simultaneously
/// (see [CR 608.2f]). If there are fewer cards than requested, all are discarded
/// (see [CR 609.3]).
///
/// [CR 701.9b]: https://yawgatog.com/resources/magic-rules/#R7019b
/// [CR 608.2f]: https://yawgatog.com/resources/magic-rules/#R6082f
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(crate) fn at_random_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    run.noting_discards(|run| {
        let count = run.scene().value(count)?.max(0);
        if count == 0 {
            return Ok(Outcome::NOTHING);
        }
        at_random_move_cards(run, players, &[count; Seat::MAX])
    })
}

/// "Discard any number of cards at random" (see [CR 701.9b]): each player chooses how many in
/// turn order, then the random discards happen together.
///
/// [CR 701.9b]: https://yawgatog.com/resources/magic-rules/#R7019b
#[cold]
#[inline(never)]
pub(crate) fn any_number_at_random_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    run.noting_discards(|run| {
        let mut counts = [0; Seat::MAX];
        for player in run.in_turn_order(players) {
            let (game, resolution) = run.resolving();
            let held = game
                .state
                .unstacked(game.state.cards_in(player, Hand).slots())
                .count();
            if held == 0 {
                continue;
            }
            let numbers = (0..=held).map(|n| L::Count::from(u8::try_from(n).unwrap_or(u8::MAX)));
            let prompt = Prompt::new(Purpose::ChooseNumber);
            let number = choices::number(game, resolution, player, numbers, prompt)?;
            counts[player as usize] = i64::from(number.to_u8_saturating());
        }
        at_random_move_cards(run, players, &counts)
    })
}

fn at_random_move_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    counts: &[i64; Seat::MAX],
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let listens = run
        .game()
        .table
        .listens_anywhere()
        .hears(event::EventKind::DiscardBatch);
    let mut per_player = [Bitboard::EMPTY; Seat::MAX];
    let mut ordered = L::Queue::<L::Slot, 128>::default();
    let mut discarded = Bitboard::EMPTY;
    let mut discarders = crate::PlayerSet::NOBODY;
    for player in run.in_turn_order(players) {
        if crate::continuous::rule_change::cant_cause_discard(
            run.state(),
            run.scene().t,
            player,
            you,
        ) {
            continue;
        }
        let count = counts[player as usize];
        if count == 0 {
            continue;
        }
        let game = run.game();
        let mut hand = game.state.cards_in(player, Hand).slots();
        crate::chance::track_discard_candidates(
            game.state, game.table, game.sink, player, hand, count,
        );
        let picked = count.min(i64::from(game.state.unstacked(hand).count()));
        if picked > 0 {
            discarders.insert(player);
        }
        for _ in 0..picked {
            let slot = crate::chance::pick_at_random(game.state, game.table, game.sink, hand)?;
            hand.remove(slot);
            ordered.push(slot)?;
            discarded.insert(slot);
            if listens {
                per_player[player as usize].insert(slot);
            }
        }
    }
    if !discarded.is_empty() {
        let game = run.game();
        caused_by(game, you, |game| {
            event::discard_in_order(game.state, game.table, game.sink, you, ordered.as_slice())
        })?;
        if listens {
            for player in run.in_turn_order(players) {
                let cards = per_player[player as usize];
                let game = run.game();
                crate::stack::trigger::discard_batch(
                    game.state,
                    game.table,
                    player,
                    Some(you),
                    cards,
                )?;
            }
        }
        for player in run.state().players_in_turn_order(discarders) {
            let game = run.game();
            crate::stack::trigger::randomized(game.state, game.table, player)?;
        }
    }
    Ok(Outcome::acted_on(run.state(), discarded))
}

/// Moves the chosen hand cards as one discard (CR 701.9a). The shared-zone move records each
/// card's own discarder before it enters the shared graveyard.
pub(crate) fn discard_batch<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    if !cards.is_empty() {
        let listens = run
            .game()
            .table
            .listens_anywhere()
            .hears(event::EventKind::DiscardBatch);
        let mut per_player = [Bitboard::EMPTY; Seat::MAX];
        if listens {
            for player in run.in_turn_order(Players::EachPlayer) {
                let hand = run.state().zone(ZoneKey::Of(player, Zone::Hand));
                per_player[player as usize] = cards & hand;
            }
        }
        let you = run.you();
        caused_by(run.game(), you, |game| {
            zones::move_all_by(game, you, cards, Zone::Graveyard, Reason::Discard)
        })?;
        if listens {
            for player in run.in_turn_order(Players::EachPlayer) {
                let cards = per_player[player as usize];
                let game = run.game();
                crate::stack::trigger::discard_batch(
                    game.state,
                    game.table,
                    player,
                    Some(you),
                    cards,
                )?;
            }
        }
    }
    Ok(Outcome::acted_on(run.state(), cards))
}

/// [`KeywordEffect::DiscardSharingNames`](vellum_card::KeywordEffect::DiscardSharingNames): each
/// player discards, together, the cards in their hand that `filter` accepts and that share a
/// name with another card there (CR 701.9a). The other card need not pass `filter`.
#[cold]
#[inline(never)]
pub(crate) fn sharing_names_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    run.noting_discards(|run| {
        let you = run.you();
        let mut discarded = Bitboard::EMPTY;
        for player in run.in_turn_order(players) {
            let state = run.state();
            let scene = run.scene();
            let table = scene.t;
            if crate::continuous::rule_change::cant_cause_discard(state, table, player, you) {
                continue;
            }
            let hand = state.zone(ZoneKey::Of(player, Zone::Hand));
            // See CR 201.2a: names in common make two cards' names the same.
            let shared = scene.passing(hand, filter).filter(|slot| {
                let names = state.names_of(table, slot);
                hand.any(|other| other != slot && same_name(names, state.names_of(table, other)))
            });
            discarded |= shared;
        }
        discard_batch(run, discarded)
    })
}
