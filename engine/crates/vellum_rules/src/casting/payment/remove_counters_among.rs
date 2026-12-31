//! "You may remove three quest counters from among permanents you control": counters of one
//! kind, taken one at a time from permanents the payer controls, as an effect resolves.
//!
//! Implements: none. Pays one shape of the optional cost that the payment module declares.

use vellum_card::{Chosen, CounterKind, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::Opt;
use crate::filter::Evaluate as _;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::zones::counters::any;

/// `player` removes `count` counters of `kind` from among the permanents they control that
/// `chosen` accepts, or does not ([CR 118.12]): what a player may do is paid as the ability
/// resolves, and a following clause "checks whether the player chose to pay an optional cost or
/// started to pay a mandatory cost, regardless of what events actually occurred." A player whose
/// permanents hold fewer counters than that can't pay and is not asked ([CR 118.3]): "A player
/// can't pay a cost without having the necessary resources to pay it fully." Each counter is
/// taken from a permanent the player picks, and one permanent may give several. A player
/// can decline at the first pick, or answer yes or no if there is only one source. The
/// outcome records whether they paid, for a following "when you do".
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_remove<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    kind: CounterKind,
    count: u8,
    chosen: &Chosen,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let among = |game: &Game<'_, L>| -> Bitboard<L::Slot> {
        (game.state.battlefield().iter().copied())
            .filter(|&slot| {
                let s = &*game.state;
                s.controller(slot) == player
                    && any::on(s, slot, Some(kind)) > 0
                    && chosen.filter.matches(s, game.table, slot, player, &words)
            })
            .collect()
    };
    let total = |game: &Game<'_, L>, able: Bitboard<L::Slot>| -> u64 {
        game.state
            .each_token(able)
            .sum(|slot| any::on(&*game.state, slot, Some(kind)))
    };
    let able = among(game);
    if total(game, able) < u64::from(count) {
        return Ok(Outcome::NOTHING);
    }
    if able.one_per_stack().count() <= 1 {
        let prompt = Prompt::remove_counters(kind, count);
        if !choices::yes_no(game, resolution, player, prompt, Bitboard::EMPTY)? {
            return Ok(Outcome::NOTHING);
        }
    }
    for taken in 0..count {
        let able = among(game);
        let slot = if let Some(only) = able.one_per_stack().sole() {
            only
        } else {
            let mut list = choices::pick_options(game, able)?;
            if taken == 0 {
                list.push(Opt::Done)?;
            }
            let prompt = Prompt::new(Purpose::RemoveCountersAmong).count(1).most(1);
            let answer = choices::pick_among(game, resolution, player, list, prompt)?;
            if answer == Opt::Done {
                return Ok(Outcome::NOTHING);
            }
            let Opt::Object(picked) = answer else {
                unreachable!("a counter payment offers permanents or a decline");
            };
            picked
        };
        // One token of a stack gives the counter, even where the stack is the only choice.
        let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
        let object = game.state.object_ref(slot);
        any::remove_counted(
            &mut Game::new(game.state, game.table, game.sink),
            object,
            kind,
            1,
            player,
        )?;
    }
    Ok(Outcome {
        did: true,
        ..Outcome::of(Bitboard::EMPTY, u32::from(count))?
    })
}
