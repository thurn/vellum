//! Library ([CR 401](https://yawgatog.com/resources/magic-rules/#R401)).
//!
//! Implements: CR 401

use vellum_card::prelude::taken_into_hand;
use vellum_card::{
    Amount, Choose, Condition, Filter, LibraryPosition, LibraryRest, Objects, Players, PutTo,
    Taken, prompt,
};

use crate::actions::reveal;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::casting;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, Reason};
use crate::resolution::Resolution;
use crate::state::{ObjectRef, State, Zone, ZoneKey};
use crate::zone::Place;
use crate::zones;
use vellum_kernel::reference::Library;

mod arranger;
mod hide;
mod owners_choice;
mod put;
mod revealed;
mod separate;
mod share;

use put::under_top;
pub(crate) use put::{battlefield_or_hand, bottom_arrange, place_of, put_rest, put_to};
pub(crate) use revealed::{rest_to_graveyard, reveal_dig};

/// The top `n` cards of a player's library, or all of it if it has fewer.
/// Uses the same card order as a draw ([`State::library_cards_from_top`]).
pub fn top<L: Layout>(s: &State<L>, player: Seat, n: u32) -> Bitboard<L::Slot> {
    s.library_cards_from_top(player)
        .take(usize::try_from(n).unwrap_or(usize::MAX))
        .collect()
}

/// Puts an object into its owner's library at `place`, from whatever zone it is in
/// ([CR 400.3](https://yawgatog.com/resources/magic-rules/#R4003)): "If an object would go to
/// any library, graveyard, or hand other than its owner's, it goes to its owner's
/// corresponding zone." A place under the top of a library with too few cards is its bottom
/// ([CR 401.7](https://yawgatog.com/resources/magic-rules/#R4017)): "If an effect causes a
/// player to put a card into a library 'Nth from the top,' and that library has fewer than N
/// cards in it, the player puts that card on the bottom of that library."
///
/// A spell leaves the stack without resolving, or is exiled instead
/// ([`crate::replacement::exiled_instead`]). A card already in the library moves within it and
/// stays the object it was, so whoever knew it still does.
pub fn put_into<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    object: ObjectRef<L>,
    place: Place,
) -> Result<(), Full> {
    if !game.state.is_current(object) {
        return Ok(());
    }
    match game.state.object(object.slot).zone() {
        Zone::Library => {
            let card = game.state.card_in(object, Library);
            return card.map_or(Ok(()), |card| game.state.reorder_library(card, place));
        }
        Zone::Stack => {
            let Some(spell) = game.state.spell(object) else {
                return Ok(());
            };
            match casting::unstack(game.state, game.table, game.sink, spell, Zone::Library)? {
                Some(Zone::Library) => {}
                Some(to) => return zones::move_to(game, object, to, Reason::Effect),
                None => return Ok(()),
            }
        }
        Zone::Hand
        | Zone::Battlefield
        | Zone::Graveyard
        | Zone::Exile
        | Zone::Nowhere
        | Zone::Merged
        | Zone::Outside
        | Zone::Ante
        | Zone::Command => {}
    }
    let (cards, to) = (Bitboard::single(object.slot), Zone::Library);
    let (reason, entry) = (Reason::Effect, Entry::default());
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_to_by(s, t, sink, player, cards, to, place, reason, entry)
}

/// Puts cards on the bottom of their owners' libraries in a random order. Their identities
/// are dealt anew among the slots they land in, so no player knows which is where
/// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "That library's owner
/// doesn't reveal the order in which the cards go into the library." The order comes from
/// the game's stream for everything but shuffles ([`crate::chance`]).
pub fn put_on_bottom_in_random_order<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let (to, place) = (Zone::Library, Place::Bottom);
    let (reason, entry) = (Reason::Effect, Entry::default());
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_to_by(s, t, sink, player, cards, to, place, reason, entry)?;
    // Rebound within each owner's library, among the slots that went there. Each takes
    // from the one random stream, by seat. A shared library is rebound once.
    for owner in s.zone_owners(to).in_seat_order() {
        let mut moved: L::Queue<L::Slot, 64> = Default::default();
        for &slot in s.library(owner) {
            if cards.contains(slot) {
                moved.push(slot)?;
            }
        }
        s.rebind_at_random(moved.as_slice())?;
    }
    Ok(())
}

/// `player` puts `n` cards from their hand on top of their library in any order, or their
/// whole hand if it has fewer
/// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two or
/// more cards in a specific position in a library at the same time, the owner of those cards
/// may arrange them in any order." One pick for each, each card going on top of the one
/// before, so the last picked is the top card: the first part of a split alone
/// ([`choices`]). The cards stay in the hand until the last is picked, then go to the
/// library at once, in the order picked. Returns the cards, in the library.
pub fn put_back<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u32,
) -> Result<Bitboard<L::Slot>, Stop> {
    let hand = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    let mut put = Bitboard::EMPTY;
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    let limit = n.min(hand.count());
    for left in (1..=limit).rev() {
        if (hand & !put).is_empty() {
            break;
        }
        let put_back = Prompt::new(Purpose::PutBack)
            .most(u16::try_from(left).unwrap_or(u16::MAX))
            .places(prompt::Place::OnTop, prompt::Place::None)
            .part(Part::First);
        let card = choices::pick(game, resolution, player, hand & !put, put_back)?;
        put.insert(card);
        order.push(card)?;
    }
    move_hand_cards_in_order(game, put, order.as_slice(), Place::Top)?;
    Ok(put)
}

/// The first part of a split takes as many cards as the player chooses
/// (see [CR 608.2d]): "the player announces these while applying the effect."
/// All chosen cards move together, each going below the one picked before it
/// ([CR 401.4]): "the owner of those cards may arrange them in any order."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
fn put_any_on_bottom<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut left = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    let prompt = Prompt::new(Purpose::PutBack)
        .places(prompt::Place::Bottom, prompt::Place::None)
        .part(Part::First);
    let mut put = Bitboard::EMPTY;
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    while !left.is_empty() {
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, prompt)? else {
            break;
        };
        left.remove(slot);
        put.insert(slot);
        order.push(slot)?;
    }
    if !put.is_empty() {
        move_hand_cards_in_order(game, put, order.as_slice(), Place::Bottom)?;
    }
    Ok(put)
}

/// Moves the cards in one event (see [`event::move_batch`]). The batch lands in game
/// order, then each arrived card goes above or below the ones picked before it
/// ([CR 401.4]): "That library's owner doesn't reveal the order in which the cards go into
/// the library."
///
/// [CR 401.4]: https://yawgatog.com/resources/magic-rules/#R4014
fn move_hand_cards_in_order<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    order: &[L::Slot],
    place: Place,
) -> Result<(), Full> {
    event::move_batch_to(
        game.state,
        game.table,
        game.sink,
        cards,
        Zone::Library,
        place,
        Reason::Effect,
        Entry::default(),
    )?;
    let state = &mut *game.state;
    for &slot in order {
        if let Some(card) = state.card_in(state.object_ref(slot), Library) {
            state.reorder_library(card, place)?;
        }
    }
    Ok(())
}

/// `player` looks at the top `n` cards of `owner`'s library, their own but for a
/// [`Taken::FaceDown`], or all of it if it has fewer, takes
/// some into their hand as `take` says, puts `top_count` of them on top of their library in
/// any order, and puts the rest where `rest` names. Looking is an exception to
/// [CR 401.2](https://yawgatog.com/resources/magic-rules/#R4012): "Players can't look at or
/// change the order of cards in a library." With fewer cards, the player follows the
/// instructions in order for the cards that are there (see [CR 609.3]). Returns the cards
/// taken into hand, or exiled face down.
///
/// What is asked, which saves and rollouts replay ([`choices`]):
///
/// - [`Taken::None`]: no hand picks.
/// - [`Taken::Choose`]: picks among the cards its filter accepts, which then go where it
///   names together ([`put::choose_from_look`]). A plain "you may reveal a [filter] card from
///   among them and put it into your hand" opens with whether to take a card and then which
///   ([`choices::may_pick`]), and the card taken is revealed
///   (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card,
///   show that card to all players for a brief time."
/// - [`Taken::ChooseTotal`]: picks that may end at any time, among the cards that still fit
///   under its total.
/// - [`Taken::ChooseRevealed`]: reveal all the cards, then the picks of a [`Taken::Choose`]. A
///   card picked that can't enter the battlefield stays in the library, and goes with the rest.
/// - [`Taken::ChooseThen`]: the first pick, and then the second among the cards left
///   ([`put::choose_twice`]).
/// - [`Taken::ChooseElse`]: the first pick, and the second only if the first took nothing
///   ([`put::choose_else`]).
/// - [`Taken::MayTakeRevealed`]: reveal all the cards, then the same optional pick.
/// - [`Taken::RevealAllMatching`]: reveal all the cards, and every card the filter accepts
///   moves where it names, with nothing asked.
/// - [`Taken::RandomRevealed`]: reveal all the cards, and one the filter accepts, picked at
///   random, moves where it names.
/// - [`Taken::OneOfEach`]: reveal all the cards, then an optional pick for each kind named, and
///   the cards picked move together ([`put::choose_each`]).
/// - [`Taken::OneOfEachLooked`]: the same picks, revealing only each card picked.
/// - [`Taken::OneOfEachType`]: reveal all the cards, then offer picks that can each count for
///   a different card type, with an end available from the first pick.
/// - [`Taken::OneOfEachCastNoncreatureType`]: the same, restricted to card types among
///   noncreature spells the player cast this turn.
/// - [`Taken::ExiledOneOfEachType`]: the same, but the cards picked are exiled and linked to
///   the source.
/// - [`Taken::FaceDown`]: a [`Purpose::Look`] pick for each card to exile face down
///   ([`hide::hide`]).
/// - `top_count > 0`: one pick for each card placed on top (from the top down), then all
///   chosen cards move to the top in that order ([CR 401.4]). With `top_optional`, each of
///   those picks opens with whether to put another card on top ([`choices::may_pick`]), and
///   the first "no" leaves the rest of the cards to `rest`.
/// - The rest: as [`put_rest`] says, at the second part of the arrangement.
///
/// `may_enter` is whether the condition of a [`PutTo::BattlefieldOrHand`] held.
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[allow(clippy::too_many_arguments)]
#[allow(clippy::too_many_lines)] // One exhaustive match, an arm per way of taking cards.
pub fn dig<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    owner: Seat,
    n: u32,
    take: Taken,
    top_count: u8,
    top_optional: bool,
    rest: LibraryRest,
    may_enter: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    let looked = if matches!(take, Taken::ChooseLooked(_)) {
        run.looked_in_library(owner)
    } else {
        top(run.state(), owner, n)
    };
    let (game, _) = run.resolving();
    zones::look_at(game, player, looked);
    let rest_place = match rest {
        LibraryRest::Bottom(_) => prompt::Place::Bottom,
        LibraryRest::Top => prompt::Place::Top,
        LibraryRest::Graveyard => prompt::Place::Graveyard,
        LibraryRest::Exile => prompt::Place::Exile,
        LibraryRest::Hand => prompt::Place::Hand,
        // They stay where they are, or are asked about one at a time.
        LibraryRest::Shuffled | LibraryRest::TopOrBottom => prompt::Place::None,
    };
    let arrange = Prompt::new(Purpose::Arrange).places(prompt::Place::Hand, rest_place);
    let cards = |cards: Bitboard<L::Slot>| u16::try_from(cards.count()).unwrap_or(u16::MAX);
    let mut taken = Bitboard::EMPTY;
    match take {
        Taken::None => {}
        Taken::Choose(&choose) | Taken::ChooseLooked(&choose) => {
            taken = put::choose_from_look(
                run, player, looked, top_count, rest_place, choose, may_enter,
            )?;
        }
        Taken::ChooseAmount(&choose, &amount) => {
            // 255 is "any number of", which a count this large is in any library.
            let count = run.scene().count_amount(amount)?;
            let count = u8::try_from(count).unwrap_or(u8::MAX);
            if count > 0 {
                let choose = Choose { count, ..choose };
                taken = put::choose_from_look(
                    run, player, looked, top_count, rest_place, choose, may_enter,
                )?;
            }
        }
        Taken::ChooseTotal(&choose) => {
            taken = put::choose_total(run, player, looked, choose)?;
        }
        Taken::ChooseRevealed(&choose) => {
            // See CR 701.20a: "To reveal a card, show that card to all players for a brief time."
            revealed::reveal_dig(run.resolving().0, owner, looked)?;
            taken = put::choose_from_look(
                run, player, looked, top_count, rest_place, choose, may_enter,
            )?;
        }
        Taken::ChooseThenRevealed(&first, &then) => {
            revealed::reveal_dig(run.resolving().0, player, looked)?;
            taken = put::choose_twice(run, player, looked, rest_place, (first, then))?;
        }
        Taken::ChooseThen(&first, &then) => {
            taken = put::choose_twice(run, player, looked, rest_place, (first, then))?;
        }
        Taken::OneOfEach(kinds, to) => {
            revealed::reveal_dig(run.resolving().0, player, looked)?;
            taken = put::choose_each(run, player, looked, *kinds, to)?;
        }
        Taken::OneOfEachLooked(kinds) => {
            let to = PutTo::Hand { reveal: true };
            taken = put::choose_each(run, player, looked, *kinds, to)?;
        }
        Taken::ChooseElse(&first, &otherwise) => {
            let picks = (first, otherwise);
            taken = put::choose_else(run, player, looked, rest_place, picks, may_enter)?;
        }
        // See CR 701.20a: "To reveal a card, show that card to all players for a brief time."
        // Every match moves, so there is nothing to ask.
        Taken::RevealAllMatching { filter, to } => {
            revealed::reveal_dig(run.resolving().0, owner, looked)?;
            taken = run.scene().passing(looked, filter);
            put::put_to(run.resolving().0, owner, taken, to)?;
        }
        Taken::RandomRevealed { filter, to } => {
            taken = random_revealed(run, owner, looked, filter)?;
            put::put_to(run.resolving().0, owner, taken, to)?;
        }
        Taken::MayTakeRevealed(filter) => {
            taken = revealed::take_one(run, player, looked, cards(looked), filter)?;
        }
        Taken::MayCastFreeBelow(&below) => {
            let below = run.scene().value(below)?;
            let (game, resolution) = run.resolving();
            taken = casting::start::offer_free_below(game, resolution, looked, player, below)?;
        }
        Taken::MayCastFree => {
            let (game, resolution) = run.resolving();
            taken = casting::start::offer_free_below(game, resolution, looked, player, i64::MAX)?;
        }
        Taken::RevealMayCastBelowOrHand(&below) => {
            taken = revealed::may_cast_below(run, player, looked, below)?;
        }
        Taken::RevealMayCastFreeAtMost(&at_most) => {
            let below = run.scene().value(at_most)?.saturating_add(1);
            revealed::reveal_dig(run.resolving().0, player, looked)?;
            let (game, resolution) = run.resolving();
            taken = casting::start::offer_free_below(game, resolution, looked, player, below)?;
        }
        Taken::OneOfEachColorPair => taken = put::choose_color_pairs(run, owner, player, looked)?,
        Taken::OneOfEachType => {
            let (game, resolution) = run.resolving();
            taken = revealed::take_by_type(game, resolution, player, looked, None, None)?;
        }
        Taken::OneOfEachCastNoncreatureType => {
            let (game, resolution) = run.resolving();
            let allowed = game.state.noncreature_types_cast(player);
            taken = revealed::take_by_type(game, resolution, player, looked, None, Some(allowed))?;
        }
        Taken::ExiledOneOfEachType => {
            let (game, resolution) = run.resolving();
            let source = resolution.needed_source();
            taken = revealed::take_by_type(game, resolution, player, looked, source, None)?;
        }
        Taken::FaceDown(n) => {
            let (game, resolution) = run.resolving();
            taken = hide::hide(game, resolution, player, looked, n, rest_place)?;
        }
        Taken::PutIf { .. }
        | Taken::IntoHand(_)
        | Taken::Alternate { .. }
        | Taken::FaceDownPile { .. }
        | Taken::RevealedPiles { .. }
        | Taken::OneFromRevealedPileRestBottom { .. }
        | Taken::SeparatedBy { .. }
        | Taken::OpponentSeparatesPiles
        | Taken::ExiledPiles { .. }
        | Taken::ExileThenShare { .. } => {
            unreachable!("dig_instruction resolves the count, or asks another player too")
        }
    }
    let (game, resolution) = run.resolving();
    // What is still in the library: not a card hidden in exile.
    let mut left = looked & game.state.in_zone(Zone::Library);
    // "All cards revealed this way that weren't put onto the battlefield" has a card picked
    // that couldn't enter; every other look leaves what was picked out of "the rest".
    if !matches!(
        take,
        Taken::ChooseRevealed(_)
            | Taken::RevealAllMatching { .. }
            | Taken::RandomRevealed { .. }
            | Taken::OneOfEach(..)
    ) {
        left &= !taken;
    }
    if top_count > 0 && !left.is_empty() {
        if top_optional {
            put::up_to_on_top(game, resolution, player, &mut left, top_count, rest_place)?;
        } else if cards(left) <= u16::from(top_count) {
            let top_only =
                Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Top);
            order_on_top(game, resolution, player, &mut left, top_only, None)?;
        } else {
            let top_split = Prompt::new(Purpose::Arrange).places(prompt::Place::Top, rest_place);
            order_on_top(
                game,
                resolution,
                player,
                &mut left,
                top_split,
                Some(top_count),
            )?;
        }
    }
    let bottom_arrange = bottom_arrange(take, top_count, arrange);
    let top_arrange = if matches!(take, Taken::None)
        || matches!(
            (take, rest),
            (
                Taken::Choose(&Choose {
                    to: PutTo::Exile,
                    ..
                }),
                LibraryRest::Top,
            )
        ) {
        Prompt::new(Purpose::Arrange).places(prompt::Place::Top, prompt::Place::Top)
    } else {
        arrange
    };
    let rest_player = if matches!(
        (take, rest),
        (
            Taken::ChooseRevealed(_),
            LibraryRest::Bottom(vellum_card::LibraryOrder::Random),
        ) | (Taken::None, LibraryRest::Graveyard)
    ) {
        owner
    } else {
        player
    };
    put_rest(
        game,
        resolution,
        rest_player,
        left,
        rest,
        (bottom_arrange, top_arrange),
    )?;
    if matches!(rest, LibraryRest::Graveyard) {
        run.keep_put_into_graveyard(left);
    } else if rest == LibraryRest::Exile {
        // "You may play the exiled card this turn."
        run.keep_found(left);
    }
    Ok(taken)
}

/// Reveals the cards `looked` at and picks one that `filter` accepts uniformly at random, or
/// none if it accepts none of them (see [CR 609.3]): "it does only as much as possible."
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
fn random_revealed<L: Layout>(
    run: &mut Run<'_, '_, L>,
    owner: Seat,
    looked: Bitboard<L::Slot>,
    filter: Filter,
) -> Result<Bitboard<L::Slot>, Stop> {
    // See CR 701.20a: "To reveal a card, show that card to all players for a brief time."
    revealed::reveal_dig(run.resolving().0, owner, looked)?;
    let accepted = run.scene().passing(looked, filter);
    if accepted.is_empty() {
        return Ok(Bitboard::EMPTY);
    }
    let game = run.game();
    let picked = crate::chance::pick_at_random(game.state, game.table, game.sink, accepted)?;
    Ok(Bitboard::single(picked))
}

/// Takes an optional card accepted by the filter. Reveal the pick if the other players
/// have not already seen the entire set (see CR 701.20a).
fn may_take_from_look<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    count: u16,
    filter: Filter,
    reveal_picked: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    // Read by the resolution, so that a filter naming a chosen value, another object or an
    // amount finds it (see [CR 607.2d](https://yawgatog.com/resources/magic-rules/#R6072d)):
    // "The second ability refers only to a choice made as a result of the first ability."
    let accepted = run.scene().passing(looked, filter);
    let (game, resolution) = run.resolving();
    let look = Prompt::new(Purpose::Look)
        .count(count)
        .most(1)
        .places(prompt::Place::Hand, prompt::Place::None);
    let picked = resolution.described_by(filter, |resolution| {
        choices::may_pick(game, resolution, player, accepted, look)
    })?;
    let Some(slot) = picked else {
        return Ok(Bitboard::EMPTY);
    };
    if reveal_picked {
        reveal::reveal(game, player, slot);
    }
    let card = game.state.object_ref(slot);
    zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
    Ok(Bitboard::single(slot))
}

/// Picks `count` cards (or all of `left` when `count` is `None`) from `left` from the top
/// down and puts them on top of their owner's library in that order ([CR 401.4]).
pub(crate) fn order_on_top<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    left: &mut Bitboard<L::Slot>,
    prompt: Prompt,
    count: Option<u8>,
) -> Result<(), Stop> {
    let cards = |cards: Bitboard<L::Slot>| u16::try_from(cards.count()).unwrap_or(u16::MAX);
    // Every other player forgets the cards' order before the arranger reorders them unseen (CR 401.4).
    if crate::engine::collapse(game.state, *left).count() >= 2 {
        game.state.hide_library_order(player, *left);
    }
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    match count {
        Some(n) => {
            for rem in (1..=u16::from(n)).rev() {
                let pick = prompt.count(cards(*left)).most(rem).part(Part::First);
                let slot = choices::pick(game, resolution, player, *left, pick)?;
                left.remove(slot);
                order.push(slot)?;
            }
        }
        None => {
            while !left.is_empty() {
                let pick = prompt.count(cards(*left)).part(Part::Second);
                let slot = choices::pick(game, resolution, player, *left, pick)?;
                left.remove(slot);
                order.push(slot)?;
            }
        }
    }
    for &slot in order.iter().rev() {
        put_into(game, player, game.state.object_ref(slot), Place::Top)?;
    }
    Ok(())
}

/// [`Effect::PutIntoLibrary`](vellum_card::Effect::PutIntoLibrary): "Put [objects] into their
/// owners' libraries [position]" (CR 400.3). The outcome is the cards that are there.
pub(crate) fn put_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    position: LibraryPosition,
) -> Result<Outcome<L>, Stop> {
    let place = match position {
        LibraryPosition::Top | LibraryPosition::FromTop(0 | 1) => Place::Top,
        LibraryPosition::Bottom => Place::Bottom,
        LibraryPosition::BottomRandom => {
            // Cards revealed from the library are in it still, and go under the rest of it.
            let cards = run.scene().objects(objects);
            if !cards.is_empty() {
                run.remember(cards)?;
                let taker = run.taker();
                let game = run.game();
                let rest = crate::stack::unstack(game, cards, Zone::Library)?;
                put_on_bottom_in_random_order(game, taker, rest)?;
            }
            return Ok(run.now_in(cards, Zone::Library));
        }
        // CR 401.7: with "fewer than N cards in it, the player puts that card on the bottom
        // of that library."
        LibraryPosition::FromTop(n) => Place::UnderTop(n - 1),
        LibraryPosition::Below(count) => under_top(run, *count)?,
        LibraryPosition::TopOrBottom => return owners_choice::put(run, objects, 1),
        LibraryPosition::FromTopOrBottom(n) => return owners_choice::put(run, objects, n),
        LibraryPosition::TopAnyOrder | LibraryPosition::TopOwnerOrder => {
            return put_in_any_order(run, objects, Place::Top, None);
        }
        LibraryPosition::TopAnyOrderByController => {
            let taker = run.taker();
            return put_in_any_order(run, objects, Place::Top, Some(taker));
        }
        LibraryPosition::BottomAnyOrder => {
            return put_in_any_order(run, objects, Place::Bottom, None);
        }
    };
    Ok(zones::put_instruction(run, objects, Zone::Library, place)?)
}

/// Moves the cards to `place` in one batch. Each owner arranges their cards in turn order
/// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two or
/// more cards in a specific position in a library at the same time, the owner of those cards
/// may arrange them in any order. That library's owner doesn't reveal the order in which the
/// cards go into the library." The player performing the instruction arranges cards of a
/// shared library. Where the card names an `arranger`, that player orders every owner's cards
/// instead (see CR 101.1). The outcome is the cards in a library.
#[cold]
#[inline(never)]
fn put_in_any_order<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    place: Place,
    arranger: Option<Seat>,
) -> Result<Outcome<L>, Stop> {
    let all = run.scene().objects(objects);
    let moving = run.elsewhere_than(objects, Zone::Library);
    let taker = run.taker();
    let known = arranger.map(|player| (player, arranger::known(run, player, moving)));
    if !moving.is_empty() {
        run.remember(moving)?;
        let game = run.game();
        let rest = crate::stack::unstack(game, moving, Zone::Library)?;
        let (to, reason, entry) = (Zone::Library, Reason::Effect, Entry::default());
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        event::move_batch_to_by(s, t, sink, taker, rest, to, place, reason, entry)?;
    }
    if let Some((player, known)) = known {
        let game = run.game();
        game.state.look(game.sink, player, known);
    }
    let placed = run.now_in(all, Zone::Library);
    for owner in run.in_turn_order(Players::EachPlayer) {
        let (game, resolution) = run.resolving();
        let s = &*game.state;
        let theirs = placed
            .objects
            .filter(|slot| s.object(slot).owner().unwrap_or(taker) == owner);
        let player = arranger.unwrap_or(owner);
        arrange_in_place(game, resolution, player, theirs, place)?;
    }
    Ok(placed)
}

/// `owner` arranges `cards`, all in their library, at `place` (CR 401.4): one pick for each
/// card while the cards left are not all interchangeable (§7.2), from the top down. Each card
/// on the bottom goes under the ones picked before it, and each on top above the ones picked
/// after it. Every card is moved to `place` before the first pick, so that the cards being
/// arranged lie together there while their owner is asked. Cards that are all alike, or one
/// card, ask nothing, but are still moved to `place`: one already deep in the library goes
/// there too. The other players forget the cards' order first when there is one to hide.
fn arrange_in_place<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    owner: Seat,
    cards: Bitboard<L::Slot>,
    place: Place,
) -> Result<(), Stop> {
    let alike = |s: &State<L>, cards| crate::engine::collapse(s, cards).count() < 2;
    if !alike(game.state, cards) {
        game.state.hide_library_order(owner, cards);
    }
    // A card chosen from deep in the library goes to `place` with the rest before the owner
    // is asked, so that a prompt showing that end of the library shows exactly these cards.
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        let state = &mut *game.state;
        if let Some(card) = state.card_in(state.object_ref(slot), Library) {
            state.reorder_library(card, place)?;
        }
    }
    let to = if place == Place::Bottom {
        prompt::Place::Bottom
    } else {
        prompt::Place::Top
    };
    let arrange = Prompt::new(Purpose::Arrange).places(to, to);
    let mut left = cards;
    // The owner orders only cards they know. Each pick offers one answer per group of
    // interchangeable cards (§7.2), which a card's identity decides. A card its owner doesn't
    // know would make the question depend on a hidden identity, and a search, which deals such
    // a card anew in each game it samples, would be asked with other answers there.
    debug_assert!(
        alike(game.state, left) || left.all(|slot| game.state.knows(owner, slot)),
        "{owner:?} is asked to order cards they don't know: {:?}",
        left.sorted(|slot| (slot, game.state.knows(owner, slot)))
    );
    let mut order: L::Queue<L::Slot, 64> = Default::default();
    while !alike(game.state, left) {
        let count = u16::try_from(left.count()).unwrap_or(u16::MAX);
        let pick = arrange.count(count).part(Part::Second);
        let slot = choices::pick(game, resolution, owner, left, pick)?;
        left.remove(slot);
        order.push(slot)?;
    }
    for &slot in game.state.in_game_order(game.table, left)?.iter() {
        order.push(slot)?;
    }
    let state = &mut *game.state;
    let mut place_one = |slot: L::Slot| -> Result<(), Full> {
        match state.card_in(state.object_ref(slot), Library) {
            Some(card) => state.reorder_library(card, place),
            None => Ok(()),
        }
    };
    if place == Place::Bottom {
        order.iter().try_for_each(|&slot| place_one(slot))?;
    } else {
        order.iter().rev().try_for_each(|&slot| place_one(slot))?;
    }
    Ok(())
}

/// [`Effect::PutBack`](vellum_card::Effect::PutBack): "[Player] puts [count] cards from their
/// hand on top of their library in any order" (CR 401.4). The outcome is the cards put
/// there.
pub(crate) fn put_back_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let mut put = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        put |= put_back(game, resolution, player, count)?;
    }
    Ok(Outcome::acted_on(run.state(), put))
}

/// [`Effect::PutAnyOnBottom`](vellum_card::Effect::PutAnyOnBottom): the outcome counts
/// the cards that reached the library, including zero when the player keeps their hand.
#[cold]
pub(crate) fn put_any_on_bottom_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let mut outcome = Outcome::NOTHING;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let put = put_any_on_bottom(game, resolution, player)?;
        outcome = outcome.with(run.now_in(put, Zone::Library))?;
    }
    Ok(outcome)
}

/// [`Effect::Dig`](vellum_card::Effect::Dig): "[Player] looks at the top [look] cards of
/// their library", takes some into their hand, puts `top` on top, and puts the rest where
/// `rest` names (CR 401.2, CR 401.4). The outcome is the cards taken.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dig_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    library: Option<&'static Players>,
    look: Amount,
    take: Taken,
    top: u8,
    top_optional: bool,
    rest: LibraryRest,
) -> Result<Outcome<L>, Stop> {
    let look = run.scene().count_amount(look)?;
    // See CR 608.2c: "The controller of the spell or ability follows its instructions in
    // the order written." Determine which instruction to follow before any cards move.
    let take = if let Taken::PutIf {
        base,
        condition,
        instead,
    } = take
    {
        taken_into_hand(if run.scene().try_holds(condition)? {
            instead
        } else {
            base
        })
    } else if let Taken::IntoHand(&amount) = take {
        // See CR 608.2h: "the answer is determined only once, when the effect is applied."
        let n = run.scene().count_amount(amount)?;
        taken_into_hand(u8::try_from(n).unwrap_or(u8::MAX))
    } else {
        take
    };
    let on_your_turn = matches!(
        take,
        Taken::Choose(&Choose {
            to: PutTo::BattlefieldOrHand {
                your_turn: true,
                ..
            },
            ..
        })
    );
    let may_enter = !on_your_turn || run.scene().try_holds(&Condition::TurnOf(Players::You))?;
    if let Taken::Alternate { other } = take {
        return revealed::alternate(run, players, look, other);
    }
    if let Taken::FaceDownPile { chooser } = take {
        return separate::instruction(run, players, look, *chooser);
    }
    if let Taken::ExiledPiles { chooser } = take {
        return separate::instruction_exiled(run, players, look, *chooser);
    }
    if let Taken::SeparatedBy { separator } = take {
        return separate::instruction_separated_by(run, players, look, *separator, rest);
    }
    if let Taken::OpponentSeparatesPiles = take {
        return separate::instruction_opponent_separates(run, players, look, rest);
    }
    if let Taken::RevealedPiles { chooser } = take {
        return separate::instruction_revealed(run, players, look, *chooser, rest);
    }
    if let Taken::OneFromRevealedPileRestBottom { chooser } = take {
        return separate::instruction_one_from_pile(run, players, look, *chooser, rest);
    }
    if let Taken::ExileThenShare {
        filter,
        max,
        chooser,
    } = take
    {
        return share::instruction(run, players, look, (*filter, max), *chooser);
    }
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let owner = match library {
            None => player,
            Some(&library) => match run.one(library) {
                Some(owner) => owner,
                None => continue,
            },
        };
        taken |= dig(
            run,
            player,
            owner,
            look,
            take,
            top,
            top_optional,
            rest,
            may_enter,
        )?;
    }
    Ok(Outcome::acted_on(run.state(), taken))
}
