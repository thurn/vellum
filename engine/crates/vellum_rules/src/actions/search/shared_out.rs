//! Found cards that go to two places: those an opponent chooses to be shuffled away, and those
//! sorted by mana value.
//!
//! Implements: none. The search belongs to the parent module.

use vellum_card::{Players, PutTo, prompt};

use crate::actions::reveal;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::filter::Evaluate as _;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::zones;
use crate::zones::library;

/// "Reveal them. An opponent chooses [count] of those cards. Shuffle the chosen cards into
/// your library and put the rest into your hand." The chosen cards stay in the library, which
/// the search shuffles afterwards. With no more than `count` cards found, all of them are
/// chosen (see CR 609.3).
#[cold]
#[inline(never)]
pub(super) fn opponent_shuffles<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
) -> Result<(), Stop> {
    let order = run.in_game_order(cards)?;
    for &slot in order.iter() {
        reveal::reveal(run.game(), player, slot);
    }
    if run.state().unstacked(cards).count() <= u32::from(count) {
        return Ok(());
    }
    let chosen = match choices::choose_opponent(run, player, Players::EachOpponent)? {
        Some(chooser) => {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose).most(u16::from(count));
            let count = count.into();
            choices::pick_up_to(game, resolution, chooser, cards, count, count, prompt)?
        }
        None => Bitboard::EMPTY,
    };
    for &slot in order.iter() {
        if !chosen.contains(slot) {
            let card = run.state().object_ref(slot);
            zones::move_to_by(run.game(), player, card, Zone::Hand, Reason::Effect)?;
        }
    }
    Ok(())
}

/// "Reveal them. An opponent chooses [count] of those cards. Shuffle the chosen cards into
/// your library and put the rest onto the battlefield." With no more than `count` cards found,
/// all of them are chosen (see CR 609.3). A chosen card found in a graveyard moves to the
/// library here, and the library is shuffled afterwards.
#[cold]
#[inline(never)]
pub(in crate::actions) fn opponent_shuffles_in<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
) -> Result<(), Stop> {
    for &slot in run.in_game_order(cards)?.iter() {
        reveal::reveal(run.game(), player, slot);
    }
    let chosen = if run.state().unstacked(cards).count() <= u32::from(count) {
        cards
    } else if let Some(chooser) = choices::choose_opponent(run, player, Players::EachOpponent)? {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Choose)
            .most(u16::from(count))
            .places(prompt::Place::None, prompt::Place::Battlefield);
        let count = count.into();
        choices::pick_up_to(game, resolution, chooser, cards, count, count, prompt)?
    } else {
        Bitboard::EMPTY
    };
    let rest = cards & !chosen;
    let buried = chosen.filter(|slot| run.state().object(slot).zone() != Zone::Library);
    zones::move_all_by(run.game(), player, buried, Zone::Library, Reason::Effect)?;
    zones::put_onto_battlefield_by(run.game(), player, rest)?;
    Ok(())
}

/// "Exile them. An opponent chooses [count] of those cards. Shuffle that card into your
/// library." The cards are exiled face up, the chosen ones move on to the library, which the
/// search shuffles afterwards, and those left in exile are returned. With no more than `count`
/// cards found, all of them are chosen (see CR 609.3).
#[cold]
#[inline(never)]
pub(super) fn exiled_opponent_shuffles<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    count: u8,
) -> Result<Bitboard<L::Slot>, Stop> {
    zones::move_all_by(run.game(), player, cards, Zone::Exile, Reason::Effect)?;
    let exiled = cards.filter(|slot| run.state().object(slot).zone() == Zone::Exile);
    let chosen = if run.state().unstacked(exiled).count() <= u32::from(count) {
        exiled
    } else if let Some(chooser) = choices::choose_opponent(run, player, Players::EachOpponent)? {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::Choose).most(u16::from(count));
        let count = count.into();
        choices::pick_up_to(game, resolution, chooser, exiled, count, count, prompt)?
    } else {
        Bitboard::EMPTY
    };
    zones::move_all_by(run.game(), player, chosen, Zone::Library, Reason::Effect)?;
    Ok(exiled & !chosen)
}

/// [`Found::Sorted`]: each card found is revealed (see
/// [CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)). Those whose mana value
/// in the library is at most `most` then go to the first place together, and the others to
/// the second (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)).
#[cold]
#[inline(never)]
pub(super) fn sorted<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    most: i8,
    (then, otherwise): (PutTo, PutTo),
) -> Result<(), Stop> {
    let matching = vellum_card::prelude::mana_value_at_most(most);
    let words = resolution.words(game);
    let you = resolution.entry.controller();
    let mut fits = Bitboard::EMPTY;
    for &slot in game.state.in_game_order(game.table, cards)?.iter() {
        reveal::reveal(game, player, slot);
        if matching.matches_x(game.state, game.table, slot, you, &words, 0) {
            fits |= Bitboard::single(slot);
        }
    }
    library::put_to(game, player, fits, then)?;
    library::put_to(game, player, cards & !fits, otherwise)?;
    Ok(())
}
