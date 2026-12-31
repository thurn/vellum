//! Library effects that reveal the cards before choosing among them.
//!
//! Implements: none. Uses the library's ordering and the kernel's reveal and zone moves.

use vellum_card::{Amount, DistinctTypes, Filter, Players, PutTo, Types, prompt};

use super::may_take_from_look;
use super::put::put_to;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::decision::{Decision, DecisionKind};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::Reason;
use crate::resolution::{Resolution, picked};
use crate::state::{ObjectRef, Zone};
use crate::zones;

/// Reveals the full set before asking whether to take one card (see CR 701.20a).
#[cold]
#[inline(never)]
pub(super) fn take_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    count: u16,
    filter: Filter,
) -> Result<Bitboard<L::Slot>, Stop> {
    reveal_dig(run.resolving().0, player, looked)?;
    may_take_from_look(run, player, looked, count, filter, false)
}

/// [`vellum_card::Taken::RevealMayCastBelowOrHand`]: reveals the cards, then offers `player` one
/// that would be a spell with mana value less than `below`, without paying its mana cost (see
/// [CR 118.9](https://yawgatog.com/resources/magic-rules/#R1189)). The number is read once, of the
/// triggering spell as it last was if it has left the stack (see CR 608.2h). The offer ends with
/// the resolution. Returns the spell cast.
#[cold]
#[inline(never)]
pub(super) fn may_cast_below<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    below: Amount,
) -> Result<Bitboard<L::Slot>, Stop> {
    let below = run.scene().value(below)?;
    let (game, resolution) = run.resolving();
    reveal_dig(game, player, looked)?;
    crate::casting::start::offer_free_below(game, resolution, looked, player, below)
}

/// Moves the remaining cards together to their owners' graveyards
/// (see [CR 400.3](https://yawgatog.com/resources/magic-rules/#R4003)): "If an object would go
/// to any library, graveyard, or hand other than its owner's, it goes to its owner's
/// corresponding zone."
#[cold]
#[inline(never)]
pub(crate) fn rest_to_graveyard<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    zones::move_all_by(game, player, cards, Zone::Graveyard, Reason::Effect)
}

/// Exiles the remaining cards together, face up
/// (see [CR 406.3](https://yawgatog.com/resources/magic-rules/#R4063)): "Exiled cards are, by
/// default, kept face up and may be examined by any player at any time."
#[cold]
#[inline(never)]
pub(super) fn rest_to_exile<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    zones::move_all_by(game, player, cards, Zone::Exile, Reason::Effect)
}

/// Puts the remaining cards into the hand together. Only their owner sees them
/// (see [CR 402.3](https://yawgatog.com/resources/magic-rules/#R4023)): "A player can’t look at
/// the cards in another player’s hand".
#[cold]
#[inline(never)]
pub(super) fn rest_to_hand<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    zones::move_all_by(game, player, cards, Zone::Hand, Reason::Effect)
}

/// Reveals the cards of this look to every player
/// (see [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a
/// card, show that card to all players for a brief time."
#[cold]
#[inline(never)]
pub(crate) fn reveal_dig<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        game.state.reveal_from_look(game.sink, player, slot);
    }
    Ok(())
}

/// Reveals the cards `looked` at and picks one that `filter` accepts uniformly at random, or
/// none if it accepts none of them (see [CR 609.3]): "it does only as much as possible."
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(super) fn take_random<L: Layout>(
    run: &mut Run<'_, '_, L>,
    owner: Seat,
    looked: Bitboard<L::Slot>,
    filter: Filter,
) -> Result<Bitboard<L::Slot>, Stop> {
    // See CR 701.20a: "To reveal a card, show that card to all players for a brief time."
    reveal_dig(run.resolving().0, owner, looked)?;
    let accepted = run.scene().passing(looked, filter);
    if accepted.is_empty() {
        return Ok(Bitboard::EMPTY);
    }
    let game = run.game();
    let picked = crate::chance::pick_at_random(game.state, game.table, game.sink, accepted)?;
    Ok(Bitboard::single(picked))
}

/// Takes a set of revealed cards with distinct card types. Each card contributes at most
/// one of its own types (see [CR 205.2b]): "Some objects have more than one card type (for
/// example, an artifact creature). Such objects satisfy the criteria for any effect that
/// applies to any of their card types."
///
/// The cards taken go to the hand. With `exile`, the source of what is resolving, they are
/// exiled instead and linked to it (see CR 607.2a), so that later instructions name those
/// still in exile; the cards returned are those that reached exile. When `allowed` is `Some`,
/// only card types in that set can be matched.
///
/// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
#[cold]
#[inline(never)]
pub(super) fn take_by_type<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    revealed: Bitboard<L::Slot>,
    exile: Option<ObjectRef<L>>,
    allowed: Option<Types>,
) -> Result<Bitboard<L::Slot>, Stop> {
    reveal_dig(game, player, revealed)?;
    let types = |game: &Game<'_, L>, slot| {
        let t = game.state.types(game.table, slot);
        match allowed {
            Some(allowed) => t.intersection(allowed),
            None => t,
        }
    };
    // Each successful addition grows the matching by one. If no remaining card can extend
    // it, the matching is maximum.
    let count = u16::try_from(game.state.unstacked(revealed).count()).unwrap_or(u16::MAX);
    let mut maximum = DistinctTypes::default();
    let most: u16 = game
        .state
        .library_cards_from_top(player)
        .take(usize::from(count))
        .map(|slot| u16::from(maximum.try_add(types(game, slot))))
        .sum();
    // The view shows which picks are left by the same types, so the prompt says which they are.
    let purpose = match allowed {
        Some(_) => Purpose::TakeByCastType,
        None => Purpose::TakeByType,
    };
    let prompt = Prompt::new(purpose).count(count).most(most).places(
        if exile.is_some() {
            prompt::Place::Exile
        } else {
            prompt::Place::Hand
        },
        prompt::Place::None,
    );
    let mut taken = Bitboard::EMPTY;
    let mut matching = DistinctTypes::default();
    for _ in 0..most {
        let offered = (revealed & !taken).filter(|slot| matching.accepts(types(game, slot)));
        let options = choices::pick_or_end_options(game, offered)?;
        let decision = Decision::options(player, DecisionKind::ChooseUpTo, options, prompt);
        let answer = resolution.answer(game, &decision)?;
        let Some(slot) = picked(&decision, answer) else {
            break;
        };
        let added = matching.try_add(types(game, slot));
        debug_assert!(added);
        taken.insert(slot);
    }
    let Some(source) = exile else {
        zones::move_all_by(game, player, taken, Zone::Hand, Reason::Effect)?;
        return Ok(taken);
    };
    zones::move_all_by(game, player, taken, Zone::Exile, Reason::Effect)?;
    let exiled = taken & game.state.in_zone(Zone::Exile);
    crate::objects::linked::link_by(game, exiled, source, resolution.text().0)?;
    Ok(exiled)
}

/// "Reveal the top [look] cards of your library. Put one of them into your hand. Then choose an
/// opponent. They put one on the bottom of your library. Then you put one into your hand", and
/// so on until the last goes to your hand
/// (see [CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of
/// the spell or ability follows its instructions in the order written." The opponent is chosen
/// only if a card is left after your first pick, and a pick of one card is no question (see
/// CR 609.3). The outcome is the cards put into the hand.
#[cold]
#[inline(never)]
pub(super) fn alternate<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    look: u32,
    other: Players,
) -> Result<Outcome<L>, Stop> {
    let mut taken = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let mut left = super::top(run.state(), player, look);
        reveal_dig(run.game(), player, left)?;
        let mut chooser = None;
        let mut yours = true;
        while !left.is_empty() {
            let picker = if yours {
                player
            } else {
                if chooser.is_none() {
                    chooser = choices::choose_opponent(run, player, other)?;
                }
                match chooser {
                    Some(opponent) => opponent,
                    None => break,
                }
            };
            let card = if let Some(only) = run.state().unstacked(left).sole() {
                only
            } else {
                let (game, resolution) = run.resolving();
                let to = if yours {
                    prompt::Place::Hand
                } else {
                    prompt::Place::Bottom
                };
                let prompt = Prompt::new(Purpose::DigAlternate)
                    .most(1)
                    .places(to, prompt::Place::None);
                choices::pick(game, resolution, picker, left, prompt)?
            };
            left.remove(card);
            let to = if yours {
                taken.insert(card);
                Zone::Hand
            } else {
                Zone::Library
            };
            if yours {
                zones::move_all_by(
                    run.game(),
                    player,
                    Bitboard::single(card),
                    to,
                    Reason::Effect,
                )?;
            } else {
                super::put_on_bottom_in_random_order(run.game(), player, Bitboard::single(card))?;
            }
            yours = !yours;
        }
    }
    Ok(Outcome::acted_on(run.state(), taken))
}

/// [`vellum_card::Taken::OneOfEachThenOne`]: a card for each kind among those `looked` at, as
/// many as can be filled with no card for two (see [`choose_cards::most_of_each`]), then one of
/// the permanent cards chosen goes to `first` and the rest of those chosen go to `others`. With
/// one permanent card chosen nothing is asked, and with none every card chosen goes to `others`.
/// Returns every card chosen.
///
/// [`choose_cards::most_of_each`]: crate::actions::choose_cards::most_of_each
#[cold]
#[inline(never)]
pub(super) fn choose_each_then_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    looked: Bitboard<L::Slot>,
    kinds: Filter,
    (first, others): (PutTo, PutTo),
) -> Result<Bitboard<L::Slot>, Stop> {
    let Filter::AnyOf(listed) = kinds else {
        return Ok(Bitboard::EMPTY);
    };
    let among = run.scene().passing(looked, kinds);
    let prompt = Prompt::new(Purpose::Choose).places(prompt::Place::Hand, prompt::Place::Graveyard);
    let chosen = crate::actions::choose_cards::most_of_each(run, player, among, listed, prompt)?;
    let chosen = chosen.objects;
    let permanents = run.scene().passing(chosen, Filter::Types(Types::PERMANENT));
    let one = if run.state().unstacked(permanents).count() > 1 {
        let prompt =
            Prompt::new(Purpose::Choose).places(prompt::Place::Battlefield, prompt::Place::Hand);
        let (game, resolution) = run.resolving();
        choices::pick_up_to(game, resolution, player, permanents, 1, 1, prompt)?
    } else {
        permanents
    };
    put_to(run.resolving().0, player, one, first)?;
    put_to(run.resolving().0, player, chosen & !one, others)?;
    Ok(chosen)
}
