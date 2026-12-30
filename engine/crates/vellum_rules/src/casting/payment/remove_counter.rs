//! "Unless you remove a counter from a permanent you control": a counter of any kind, from any
//! permanent the payer chooses, as an effect resolves.
//!
//! Implements: none. Pays one shape of the optional cost that the payment module declares.

use vellum_card::{Chosen, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::Opt;
use crate::filter::Evaluate as _;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::zones::counters::any;

/// `player` picks a permanent of theirs that `chosen` accepts and that has a counter, and removes
/// one counter from it, or ends at the pick and does not pay (see CR 118.12a). A player with no
/// such permanent can't pay and is not asked ([CR 118.3]): "A player can't pay a cost without
/// having the necessary resources to pay it fully." A permanent with counters of two kinds or more
/// asks which kind leaves it. Returns whether they paid.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_remove_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let able: Bitboard<L::Slot> = (game.state.battlefield().iter().copied())
        .filter(|&slot| {
            let s = &*game.state;
            s.controller(slot) == player
                && any::on(s, slot, None) > 0
                && chosen.filter.matches(s, game.table, slot, player, &words)
        })
        .collect();
    if able == Bitboard::EMPTY {
        return Ok(false);
    }
    let mut list = choices::pick_options(game, able)?;
    list.push(Opt::Done)?;
    let prompt = Prompt::new(Purpose::RemoveCountersAmong).count(1).most(1);
    let answer = choices::pick_among(game, resolution, player, list, prompt)?;
    let Opt::Object(picked) = answer else {
        return Ok(false);
    };
    let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, picked)?;
    let kind = if let Some(only) = any::only_kind(game.state, slot, None) {
        only
    } else {
        let question =
            any::question(game.state, player, slot, None, false)?.expect("two kinds or more");
        let answer = resolution.answer(game, &question)?;
        any::answered(question.candidates.option(answer)).expect("a cost's removal has no Done")
    };
    let object = game.state.object_ref(slot);
    any::remove_counted(
        &mut Game::new(game.state, game.table, game.sink),
        object,
        kind,
        1,
        player,
    )?;
    Ok(true)
}
