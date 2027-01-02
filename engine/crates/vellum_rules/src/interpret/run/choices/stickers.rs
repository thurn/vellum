//! "You may put a sticker on a nonland permanent you own"
//! ([`vellum_card::ChoiceEffect::PlaceSticker`], see [CR 123.3]).
//!
//! A name sticker's place in the name is another question, for the controller of the object (see
//! CR 123.6b).
//!
//! Implements: none. Asks the questions, and [`crate::zones::stickers`] puts the sticker there.
//!
//! [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233

use vellum_card::{Effect, Objects, Players, Prompt, Purpose, StickerId, StickerKind, StickerSpec};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::resolution::Resolution;
use crate::zones::stickers;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::event::Event;

/// The player may choose an object among `on` that they own, then a sticker for it, as many times
/// as `spec` allows. Then `then` runs, with the objects stickered and their number. The game asks
/// nothing with no legal sticker for any object, which is so in every game with no sheets.
///
/// A sole object is not asked about: the question of which sticker names it, and can be declined.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    on: Objects,
    spec: &'static StickerSpec,
    then: &'static [Effect],
) -> Result<Outcome<L>, Stop> {
    let mut stickered = Bitboard::EMPTY;
    let mut placed = 0u8;
    if let Some(player) = run.one(player).filter(|_| run.state().has_sheets()) {
        for _ in 0..spec.limit {
            let Some(slot) = place_one(run, player, on, spec)? else {
                break;
            };
            stickered.insert(slot);
            placed += 1;
        }
    }
    let outcome = Outcome::of_count(stickered, L::Count::from(placed));
    run.carry_out_sequence_after(outcome, then)
}

/// Asks `player` for one object of `on` that they own (see [CR 123.3b]): "A player can’t put a sticker
/// on an object that they don’t own." Then for one sticker, which they pay for and put on it. The
/// slot of the object, or none if they declined or could not.
///
/// [CR 123.3b]: https://yawgatog.com/resources/magic-rules/#R1233b
fn place_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    on: Objects,
    spec: &'static StickerSpec,
) -> Result<Option<L::Slot>, Stop> {
    let cap = match spec.free_up_to {
        Some(cap) => Some(run.amount_for(player, *cap)?),
        None => None,
    };
    let stickers = stickers::legal(run.state(), run.game.table, player, spec, cap);
    let owned =
        (run.scene().objects(on)).filter(|slot| run.state().object(slot).owner() == Some(player));
    if stickers.is_empty() || owned.is_empty() {
        return Ok(None);
    }
    let (game, resolution) = run.resolving();
    let sole = owned
        .one_per_stack()
        .sole()
        .filter(|&slot| game.state.multiplicity(slot) == 1);
    let slot = if let Some(sole) = sole {
        sole
    } else {
        let prompt = Prompt::new(Purpose::StickerObject).most(1);
        match choices::pick_or_end(game, resolution, player, owned, prompt)? {
            Some(slot) => slot,
            None => return Ok(None),
        }
    };
    let prompt = stickers::prompt(game.state, player, spec, cap, sole.is_none());
    let chosen = choices::mode_about(
        game,
        resolution,
        player,
        stickers::options(&stickers),
        prompt,
        Bitboard::single(slot),
    )?;
    if chosen == Purpose::NO_STICKER {
        return Ok(None);
    }
    // One token of a stack becomes an object apart from the others.
    let slot = split_one(game.state, game.sink, slot)?;
    let (source, on) = (resolution.entry.card(), (player, slot));
    let placed = stickers::put(game, source, on, &stickers, chosen, cap.is_none())?;
    let Some((id, kind)) = placed else {
        return Ok(None);
    };
    if kind == StickerKind::Name {
        choose_position(game, resolution, slot, id)?;
    }
    stickers::announce(game, player, slot, kind)?;
    Ok(Some(slot))
}

/// Has the controller of the object in `slot`, who may be another player than the one who places the
/// name sticker `id` on it, choose where its words go (see CR 123.6b).
///
/// The sticker is on the object already, before every word, so that the options are read from it.
fn choose_position<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    slot: L::Slot,
    id: StickerId,
) -> Result<(), Stop> {
    let after = choices::mode_about(
        game,
        resolution,
        game.state.controller(slot),
        0..stickers::positions(game.state, game.table, slot),
        Prompt::new(Purpose::NamePosition),
        Bitboard::single(slot),
    )?;
    Ok(stickers::settle_position(game, slot, id, after)?)
}

/// The controller chooses a letter, then `then` runs with it ([`vellum_card::NameMetric::BeginsChosen`]).
pub(super) fn choose_letter<L: Layout>(
    run: &mut Run<'_, '_, L>,
    then: &'static [Effect],
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.chooser(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::ChooseLetter);
    let place = choices::mode_about(game, resolution, player, 0..26, prompt, Bitboard::EMPTY)?;
    let words = Purpose::letter(place);
    game.sink.note(Event::WordsChosen { player, words });
    run.registers.letter = Some(words.as_bytes()[0]);
    let before = run.registers.outcome;
    run.carry_out_sequence_after(before, then)
}
