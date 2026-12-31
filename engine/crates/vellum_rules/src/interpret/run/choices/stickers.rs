//! "You may put a sticker on a nonland permanent you own"
//! ([`vellum_card::ChoiceEffect::PlaceSticker`], see [CR 123.3]).
//!
//! A name sticker's place in the name is another question, for the controller of the object (see
//! CR 123.6b).
//!
//! Implements: CR 123.3, CR 107.17a
//!
//! [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233

use vellum_card::{
    CounterKind, Effect, Objects, Players, Prompt, Purpose, StickerDef, StickerFace, StickerId,
    StickerSpec,
};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::parts::pay_player_counter_count;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::resolution::Resolution;
use crate::stack::trigger;
use crate::state::ObjectRef;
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

/// The stickers that `player` may place now, by [CR 123.3]: "that player chooses a sticker that is
/// not currently on any objects they own from among the stickers they have access to". One with a
/// cost needs that many tickets ([CR 123.3c]): "If they don’t have that much {TK}, they can’t put
/// that sticker on an object." Without a cost to pay, `cap` is the highest cost it may have. An
/// ability sticker is offered only once the game has its rules text.
///
/// [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233
/// [CR 123.3c]: https://yawgatog.com/resources/magic-rules/#R1233c
fn legal<L: Layout>(
    run: &Run<'_, '_, L>,
    player: Seat,
    spec: &StickerSpec,
    cap: Option<L::Count>,
) -> Vec<(StickerId, StickerDef)> {
    let s = run.state();
    let most = cap.unwrap_or_else(|| s.player_counters_of(player, CounterKind::Ticket));
    let mut stickers = s.unused_stickers(player);
    stickers.retain(|(_, sticker)| {
        spec.kind.is_none_or(|kind| sticker.face.kind() == kind)
            && L::Count::from(sticker.tickets) <= most
            && !matches!(sticker.face, StickerFace::Ability([]))
    });
    stickers
}

/// Asks `player` for one object of `on` that they own ([CR 123.3b]): "A player can’t put a sticker
/// on an object that they don’t own." Then for one sticker, which they pay for and put on it. The
/// slot of the object, or none if they declined or could not. The cost is a ticket symbol with a
/// number ([CR 107.17a]): "To pay that cost, a player removes that many ticket counters from
/// themselves."
///
/// [CR 107.17a]: https://yawgatog.com/resources/magic-rules/#R10717a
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
    let stickers = legal(run, player, spec, cap);
    let owned =
        (run.scene().objects(on)).filter(|slot| run.state().object(slot).owner() == Some(player));
    if stickers.is_empty() || owned.is_empty() {
        return Ok(None);
    }
    let (game, resolution) = run.resolving();
    let slot = if let Some(sole) = owned.sole() {
        sole
    } else {
        let prompt = Prompt::new(Purpose::StickerObject).most(1);
        match choices::pick_or_end(game, resolution, player, owned, prompt)? {
            Some(slot) => slot,
            None => return Ok(None),
        }
    };
    let options = std::iter::once(Purpose::NO_STICKER)
        .chain(stickers.iter().map(|&(id, _)| Purpose::sticker_option(id)));
    let chosen = choices::mode_about(
        game,
        resolution,
        player,
        options,
        Prompt::new(Purpose::ChooseSticker),
        Bitboard::single(slot),
    )?;
    let Some(id) = Purpose::sticker_of_option(chosen) else {
        return Ok(None);
    };
    let &(_, sticker) = (stickers.iter())
        .find(|&&(offered, _)| offered == id)
        .expect("one of the stickers offered");
    if cap.is_none() {
        let cost = L::Count::from(sticker.tickets);
        let kind = CounterKind::Ticket;
        pay_player_counter_count(game.state, game.table, game.sink, player, kind, cost)?;
    }
    // One token of a stack becomes an object apart from the others.
    let slot = split_one(game.state, game.sink, slot)?;
    let object = game.state.object_ref(slot);
    let source = resolution.entry.card();
    game.state.put_sticker(source, object, id, 0)?;
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    if matches!(sticker.face, StickerFace::Name(_)) {
        choose_position(game, resolution, object, id)?;
    }
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        let kind = sticker.face.kind();
        trigger::sticker_placed(game.state, game.table, player, object, kind)?;
    }
    Ok(Some(slot))
}

/// Has the controller of `object`, who may be another player than the one who places the name sticker
/// `id` on it, choose where its words go, then tells its new name (see [CR 123.6b]): "that object’s
/// controller chooses a position in that object’s name for the word in the name sticker to be
/// added, then announces that object’s new name."
///
/// The sticker is on the object already, before every word, so that the options are read from it.
///
/// [CR 123.6b]: https://yawgatog.com/resources/magic-rules/#R1236b
fn choose_position<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    object: ObjectRef<L>,
    id: StickerId,
) -> Result<(), Stop> {
    let controller = game.state.controller(object.slot);
    let names = game.state.names_with_new_sticker(game.table, object).len();
    let positions = 0..u8::try_from(names).unwrap_or(u8::MAX);
    let after = choices::mode_about(
        game,
        resolution,
        controller,
        positions,
        Prompt::new(Purpose::NamePosition),
        Bitboard::single(object.slot),
    )?;
    if after > 0 {
        (game.state).set_sticker_position(object.slot, id, u16::from(after));
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    }
    if let Some(words) = game.state.stickered_name(game.table, object.slot) {
        game.sink.note(Event::WordsChosen {
            player: controller,
            words,
        });
    }
    Ok(())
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
