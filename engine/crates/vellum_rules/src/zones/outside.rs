//! Instructions that bring cards into the game.
//!
//! Implements: none. Resolves wishes using the kernel’s sideboard store.

use vellum_card::{CastTerms, Filter, Players, Prompt, Purpose};

use crate::actions::reveal;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::filter::Evaluate;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Reason};
use crate::state::Zone;
use crate::zone::Place;
use crate::zones::library;

/// A wish offers the controller each eligible name once, with a way to decline. The chosen
/// occurrence is revealed to everyone and moves into its owner's hand. No objects are made
/// for the other choices.
///
/// See [CR 400.11]: "An object is outside the game if it isn’t in any of the game’s zones.
/// Outside the game is not a zone."
///
/// [CR 400.11]: https://yawgatog.com/resources/magic-rules/#R40011
pub(crate) fn wish<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let player = run.resolution().controller();
    wish_for(run, player, filter)
}

/// [`wish`] for `player`, as learn's Lesson card is brought in by the player who learns.
pub(crate) fn wish_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    bring_in(run, player, filter, To::RevealedHand, true)
}

/// [`Bring::WishOrExile`](vellum_card::Bring::WishOrExile): [`wish`], which also offers each
/// face-up card in exile that the player owns and `filter` accepts. A face-down card is not
/// offered, whoever may look at it: it has no characteristics there (see [CR 406.3a]).
///
/// [CR 406.3a]: https://yawgatog.com/resources/magic-rules/#R4063a
pub(crate) fn wish_or_exile<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let player = run.resolution().controller();
    bring_in(run, player, filter, To::HandAlsoFromExile, true)
}

/// [`KeywordEffect::WishUnrevealed`](vellum_card::KeywordEffect::WishUnrevealed): [`wish`] for a
/// card that goes into its owner's hand or on top of their library, as `to` says. The effect does
/// not say to reveal it, so its owner alone knows which card it is.
pub(crate) fn wish_unrevealed<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
    to: Zone,
) -> Result<Outcome<L>, Stop> {
    let player = run.resolution().controller();
    let to = if to == Zone::Library {
        To::LibraryTop
    } else {
        To::UnrevealedHand
    };
    bring_in(run, player, filter, to, true)
}

/// [`KeywordEffect::PutFromOutsideUnrevealed`](vellum_card::KeywordEffect::PutFromOutsideUnrevealed):
/// [`wish_unrevealed`] into the hand that the player can't decline.
pub(crate) fn put_from_outside_unrevealed<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: Filter,
) -> Result<Outcome<L>, Stop> {
    let player = run.resolution().controller();
    bring_in(run, player, filter, To::UnrevealedHand, false)
}

/// Where [`bring_in`] puts the card, and who sees it on the way.
#[derive(Clone, Copy, PartialEq, Eq)]
enum To {
    /// Its owner's hand, revealed to everyone.
    RevealedHand,
    /// The same, with their face-up cards in exile offered too.
    HandAlsoFromExile,
    /// Its owner's hand, seen by nobody else.
    UnrevealedHand,
    /// The top of its owner's library, seen by nobody else.
    LibraryTop,
}

/// Offers `player` each card they own outside the game that passes `filter`, and moves the one they
/// choose to `to`. With [`To::HandAlsoFromExile`], their face-up cards in exile that pass it are
/// offered too, and the chosen one is put into their hand without a reveal, since it is in a public
/// zone. Where `optional` is false the player takes one if any is offered, and is asked only when
/// there are two or more to choose between.
fn bring_in<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    filter: Filter,
    to: To,
    optional: bool,
) -> Result<Outcome<L>, Stop> {
    let from_exile = to == To::HandAlsoFromExile;
    let (game, resolution) = run.resolving();
    // See [CR 724.4]: "If information about cards outside the game would be visible to
    // the player being controlled, it’s visible only to that player, not the controller
    // of the player." The controller cannot choose an outside card on that player's behalf.
    //
    // [CR 724.4]: https://yawgatog.com/resources/magic-rules/#R7244
    let outside = game.state.decider(player) == player;
    if !outside && !from_exile {
        return Ok(Outcome::NOTHING);
    }
    let words = resolution.words(game);
    let mut options: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
    for (index, card) in (game.state.sideboard(game.table, player)).filter(|_| outside) {
        if crate::filter::matches_outside(
            &filter,
            game.table.def(card),
            player,
            &words,
            vellum_kernel::UnsignedNumber::to_u32_saturating(resolution.x()),
        ) && !options.iter().any(|&option| {
            matches!(option, Opt::Number(previous)
                    if game.table.sideboard_card(
                        player,
                        vellum_kernel::UnsignedNumber::to_u8_saturating(previous),
                    ) == Some(card))
        }) {
            options.push(Opt::Number(L::Count::from(index)))?;
        }
    }
    if from_exile {
        let owned = (game.state.in_zone(Zone::Exile)).filter(|slot| {
            let object = game.state.object(slot);
            object.owner() == Some(player) && !object.face().is_face_down()
        });
        let passing = filter.select(game.state, game.table, owned, player, &words);
        for &slot in game.state.in_game_order(game.table, passing)?.iter() {
            options.push(Opt::Object(slot))?;
        }
    }
    if options.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let chosen = if !optional && options.len() == 1 {
        options.iter().next().copied()
    } else {
        let kind = if optional {
            options.push(Opt::Done)?;
            DecisionKind::ChooseUpTo
        } else {
            DecisionKind::ChooseObject
        };
        let decision = Decision::options(player, kind, options, Prompt::new(Purpose::Wish).most(1));
        let answer = resolution.answer(game, &decision)?;
        decision.candidates.option(answer)
    };
    let index = match chosen {
        Some(Opt::Number(index)) => index,
        Some(Opt::Object(slot)) => {
            event::move_one(
                game.state,
                game.table,
                game.sink,
                slot,
                Zone::Hand,
                Reason::Effect,
            )?;
            return Ok(Outcome::acted_on(
                game.state,
                std::iter::once(slot).collect(),
            ));
        }
        _ => return Ok(Outcome::NOTHING),
    };
    let slot = game
        .state
        .prepare_sideboard_card(
            game.table,
            player,
            vellum_kernel::UnsignedNumber::to_u8_saturating(index),
        )?
        .expect("the wish chose an available sideboard occurrence");
    if to == To::LibraryTop {
        let card = game.state.object_ref(slot);
        library::put_into(game, player, card, Place::Top)?;
        super::look_at(game, player, Bitboard::single(slot));
    } else {
        // See CR 400.2: a hand is a hidden zone, so a card that no effect reveals is known to its
        // owner alone.
        if to != To::UnrevealedHand {
            reveal::reveal(game, player, slot);
        }
        event::move_one(
            game.state,
            game.table,
            game.sink,
            slot,
            Zone::Hand,
            Reason::Effect,
        )?;
    }
    Ok(Outcome::acted_on(
        game.state,
        std::iter::once(slot).collect(),
    ))
}

/// [`Bring::WishTwoDifferentOpponentChooses`](vellum_card::Bring::WishTwoDifferentOpponentChooses):
/// the controller may name two cards of different names that they own outside the game (see
/// [CR 400.11b]), or none. Both are revealed, an opponent the controller picks chooses one, and that
/// one is put into its owner's hand. The other stays outside the game. A player with fewer than two
/// names there reveals nothing, since the instruction asks for exactly two.
///
/// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
#[cold]
#[inline(never)]
pub(crate) fn wish_two_opponent_chooses<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let (game, resolution) = run.resolving();
    // The controller of the player sees no card outside the game, so can't choose one
    // ([`bring_in`], see CR 724.4).
    if game.state.decider(player) != player {
        return Ok(Outcome::NOTHING);
    }
    // One sideboard index for each name.
    let mut names: Vec<(u8, L::Card)> = Vec::new();
    for (index, card) in game.state.sideboard(game.table, player) {
        if !names.iter().any(|&(_, other)| other == card) {
            names.push((vellum_kernel::UnsignedNumber::to_u8_saturating(index), card));
        }
    }
    if names.len() < 2 {
        return Ok(Outcome::NOTHING);
    }
    let mut picked: Vec<(u8, L::Card)> = Vec::with_capacity(2);
    for kind in [DecisionKind::ChooseUpTo, DecisionKind::ChooseObject] {
        let mut options: L::Queue<Opt<L>, { crate::decision::OPTIONS }> = Default::default();
        let offered = (names.iter()).filter(|&&(_, card)| picked.iter().all(|p| p.1 != card));
        for &(index, _) in offered {
            options.push(Opt::Number(L::Count::from(index)))?;
        }
        // Only the first choice can be declined: it is two cards or none.
        if picked.is_empty() {
            options.push(Opt::Done)?;
        }
        let decision = Decision::options(player, kind, options, Prompt::new(Purpose::Wish).most(1));
        let answer = resolution.answer(game, &decision)?;
        let Some(Opt::Number(index)) = decision.candidates.option(answer) else {
            return Ok(Outcome::NOTHING);
        };
        let index = vellum_kernel::UnsignedNumber::to_u8_saturating(index);
        picked.extend(names.iter().copied().find(|&(other, _)| other == index));
    }
    // Both are objects outside the game while the opponent chooses between them. Every copy of a
    // name gets one, the first is shown, and all of them are withdrawn after the choice.
    let mut shown: Bitboard<L::Slot> = Bitboard::EMPTY;
    let mut objects: Vec<(u8, L::Slot)> = Vec::with_capacity(2);
    for &(index, card) in &picked {
        let offered = game
            .state
            .offer_from_sideboard(game.table, player, &|c| c == card)?;
        if let Some(&slot) = game.state.unstacked(offered).sorted(|slot| slot).first() {
            reveal::reveal(game, player, slot);
            shown.insert(slot);
            objects.push((index, slot));
        }
    }
    let Some(chooser) = choices::choose_opponent(run, player, Players::EachOpponent)? else {
        run.game().state.withdraw_offered()?;
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Choose).most(1);
    let chosen = choices::pick_up_to(game, resolution, chooser, shown, 1, 1, prompt)?;
    game.state.withdraw_offered()?;
    let Some(&(index, _)) = objects.iter().find(|&&(_, slot)| chosen.contains(slot)) else {
        return Ok(Outcome::NOTHING);
    };
    let Some(slot) = (game.state).prepare_sideboard_card(game.table, player, index)? else {
        return Ok(Outcome::NOTHING);
    };
    reveal::reveal(game, player, slot);
    event::move_one(
        game.state,
        game.table,
        game.sink,
        slot,
        Zone::Hand,
        Reason::Effect,
    )?;
    Ok(Outcome::acted_on(
        game.state,
        std::iter::once(slot).collect(),
    ))
}

/// "You may play a card you own from outside the game this turn" (see [CR 400.11b]). Each card the
/// player owns outside the game may be played until the turn ends, and one of them alone: the
/// permissions share one use. The card is chosen as it is played, for its costs and at the time it
/// could be played from a hand, so nothing is asked now. The objects of the others go as it is played,
/// or as the turn ends.
///
/// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
pub(crate) fn play_this_turn<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let (game, _) = run.resolving();
    let cards = game.state.offer_sideboard(game.table, player)?;
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let terms = CastTerms {
        max_casts: Some(1),
        ..CastTerms::PLAIN.played()
    };
    let until = crate::state::Duration::EndOfTurn;
    crate::casting::start::permit_cards(run, Some(player), cards, until, terms, false)?;
    Ok(Outcome::acted_on(run.state(), cards))
}

/// "Cast any number of [spells] from among cards you own outside the game without paying their mana
/// costs" (see [CR 400.11b]): "Some effects bring cards into a game from outside the game." The cards
/// that `filter` accepts are objects while their owner casts one after another (see CR 608.2g), and
/// each card cast enters the game as it goes on the stack. The others are outside the game still.
/// The outcome is the spells cast.
///
/// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
#[cold]
#[inline(never)]
pub(crate) fn cast_any_number_free<L: Layout>(
    run: &mut Run<'_, '_, L>,
    filter: &'static Filter,
) -> Result<Outcome<L>, Stop> {
    let player = run.you();
    let (game, resolution) = run.resolving();
    // The controller of the player sees no card outside the game, so can't choose one ([`bring_in`],
    // see CR 724.4).
    if game.state.decider(player) != player {
        return Ok(Outcome::NOTHING);
    }
    let words = resolution.words(game);
    let x = vellum_kernel::UnsignedNumber::to_u8_saturating(resolution.x());
    let table = game.table;
    let accepts =
        |card| crate::filter::matches_outside(filter, table.def(card), player, &words, x.into());
    let cards = (game.state).offer_from_sideboard(table, player, &accepts)?;
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let cast = crate::casting::start::cast_any_number_of_kind_free(run, cards, player, filter)?;
    run.game().state.withdraw_offered()?;
    Ok(Outcome::acted_on(run.state(), cast))
}

/// Whether `player` owns a card outside the game, in their sideboard, that passes `filter`, as
/// learn asks before it offers to reveal a Lesson card.
pub(crate) fn owns_outside<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    filter: Filter,
) -> bool {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    game.state.sideboard(game.table, player).any(|(_, card)| {
        crate::filter::matches_outside(
            &filter,
            game.table.def(card),
            player,
            &words,
            vellum_kernel::UnsignedNumber::to_u32_saturating(resolution.x()),
        )
    })
}
