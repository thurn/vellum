//! Which stickers a player may put on an object, and putting one there ([CR 123.3]). An instruction
//! asks for one as it is carried out, and sticker kicker as its cost is paid.
//!
//! Implements: CR 123.3, CR 107.17a
//!
//! [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233

use vellum_card::{
    CounterKind, Prompt, Purpose, StickerDef, StickerFace, StickerId, StickerKind, StickerSpec,
};

use crate::casting::parts::pay_player_counter_count;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::stack::trigger;
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::UnsignedNumber;
use vellum_kernel::event::Event;

/// The stickers that `player` may place now, by [CR 123.3]: "that player chooses a sticker that is
/// not currently on any objects they own from among the stickers they have access to". One with a
/// cost needs that many tickets ([CR 123.3c]): "If they don’t have that much {TK}, they can’t put
/// that sticker on an object." Without a cost to pay, `cap` is the highest cost it may have. An
/// ability sticker is offered only once the game has its rules text.
///
/// [CR 123.3]: https://yawgatog.com/resources/magic-rules/#R1233
/// [CR 123.3c]: https://yawgatog.com/resources/magic-rules/#R1233c
pub(crate) fn legal<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spec: &StickerSpec,
    cap: Option<L::Count>,
) -> Vec<(StickerId, StickerDef)> {
    let most = cap.unwrap_or_else(|| s.player_counters_of(player, CounterKind::Ticket));
    let mut stickers = s.unused_stickers(player);
    stickers.retain(|(id, sticker)| {
        spec.kind.is_none_or(|kind| sticker.face.kind() == kind)
            && L::Count::from(sticker.tickets) <= most
            && (!matches!(sticker.face, StickerFace::Ability(_)) || has_text(s, t, player, *id))
    });
    stickers
}

/// Whether the game has the abilities of the ability sticker `id` of `player`'s.
fn has_text<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, id: StickerId) -> bool {
    (s.sheets(player))
        .find(|&(place, _)| place == id.sheet)
        .is_some_and(|(_, sheet)| t.sticker_grants::<L>(sheet, id.slot).next().is_some())
}

/// The question which of the stickers that [`legal`] finds goes on an object, which `player` chose
/// in the question before it if `again`.
pub(crate) fn prompt<L: Layout>(
    s: &State<L>,
    player: Seat,
    spec: &StickerSpec,
    cap: Option<L::Count>,
    again: bool,
) -> Prompt {
    let most = cap.unwrap_or_else(|| s.player_counters_of(player, CounterKind::Ticket));
    let most = u16::try_from(UnsignedNumber::to_u64(most)).unwrap_or(u16::MAX);
    Prompt::sticker(spec.kind, most, cap.is_some(), again)
}

/// The answers to [`Purpose::ChooseSticker`]: no sticker, and then each of `stickers`.
pub(crate) fn options(stickers: &[(StickerId, StickerDef)]) -> impl Iterator<Item = u8> {
    std::iter::once(Purpose::NO_STICKER)
        .chain(stickers.iter().map(|&(id, _)| Purpose::sticker_option(id)))
}

/// Puts the sticker of the answer `chosen`, one of `stickers`, on the object in `slot`, which
/// `player` owns, as an effect of `source`. If it is `paid` for, its cost is a ticket symbol with a
/// number ([CR 107.17a]): "To pay that cost, a player removes that many ticket counters from
/// themselves." Returns the sticker, unless the answer was none. The words of a name sticker go
/// before every other word until [`settle_position`], and [`announce`] ends the placement.
///
/// [CR 107.17a]: https://yawgatog.com/resources/magic-rules/#R10717a
pub(crate) fn put<L: Layout>(
    game: &mut Game<'_, L>,
    source: L::Card,
    (player, slot): (Seat, L::Slot),
    stickers: &[(StickerId, StickerDef)],
    chosen: u8,
    paid: bool,
) -> Result<Option<(StickerId, StickerKind)>, Full> {
    let Some(id) = Purpose::sticker_of_option(chosen) else {
        return Ok(None);
    };
    let &(_, sticker) = (stickers.iter())
        .find(|&&(offered, _)| offered == id)
        .expect("one of the stickers offered");
    if paid {
        let cost = L::Count::from(sticker.tickets);
        let kind = CounterKind::Ticket;
        pay_player_counter_count(game.state, game.table, game.sink, player, kind, cost)?;
    }
    let object = game.state.object_ref(slot);
    game.state.put_sticker(source, object, id, 0)?;
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    Ok(Some((id, sticker.face.kind())))
}

/// How many places the words of the name sticker just put on the object in `slot` may go to (see
/// CR 123.6b), one for each name that it could have.
pub(crate) fn positions<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u8 {
    let names = s.names_with_new_sticker(t, s.object_ref(slot)).len();
    u8::try_from(names).unwrap_or(u8::MAX)
}

/// Has the words of the name sticker `id` go after the first `after` words of the name of the object
/// in `slot`, as its controller chose, and tells the new name (see [CR 123.6b]): "that object’s
/// controller chooses a position in that object’s name for the word in the name sticker to be
/// added, then announces that object’s new name."
///
/// [CR 123.6b]: https://yawgatog.com/resources/magic-rules/#R1236b
pub(crate) fn settle_position<L: Layout>(
    game: &mut Game<'_, L>,
    slot: L::Slot,
    id: StickerId,
    after: u8,
) -> Result<(), Full> {
    if after > 0 {
        (game.state).set_sticker_position(slot, id, u16::from(after));
        crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    }
    if let Some(words) = game.state.stickered_name(game.table, slot) {
        let player = game.state.controller(slot);
        game.sink.note(Event::WordsChosen { player, words });
    }
    Ok(())
}

/// Has what triggers on `player` putting a sticker of `kind` on the object in `slot` trigger, once it
/// is in its place.
pub(crate) fn announce<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    slot: L::Slot,
    kind: StickerKind,
) -> Result<(), Full> {
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        let object = game.state.object_ref(slot);
        trigger::sticker_placed(game.state, game.table, player, object, kind)?;
    }
    Ok(())
}
