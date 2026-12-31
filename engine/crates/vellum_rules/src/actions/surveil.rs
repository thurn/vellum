//! Surveil (see [CR 701.25](https://yawgatog.com/resources/magic-rules/#R70125)).
//!
//! Implements: CR 701.25a, CR 701.25c, CR 701.25d

use vellum_card::prompt::Place;
use vellum_card::{Act, Amount, Players, Zone};

use super::scry::order_on_top;
use crate::bitboard::Bitboard;
use crate::card::{Part, Prompt, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Number};
use crate::replacement::event::{Event, EventKind, Reason};
use crate::resolution::Resolution;
use crate::state::TurnFlag;
use crate::table::Capability;
use crate::{zones, zones::library};

/// When a player surveils ([CR 701.25a](https://yawgatog.com/resources/magic-rules/#R70125a)):
/// "To 'surveil N' means to look at the top N cards of your library, then put any number of
/// them into your graveyard and the rest on top of your library in any order."
/// Returns the cards that went to the graveyard and how many it left on top of the library.
fn surveil<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    count: u32,
) -> Result<(Bitboard<L::Slot>, L::Count), Stop> {
    // CR 701.25c: "If a player is instructed to surveil 0, no surveil event occurs. Abilities
    // that trigger whenever a player surveils won't trigger."
    if count == 0 {
        return Ok((Bitboard::EMPTY, L::Count::ZERO));
    }
    // "You may look at an additional two cards each time you surveil": part of what is
    // surveilled.
    let count = crate::replacement::surveil_count(game, player, count)?;
    let looked = library::top(game.state, player, count);
    let prompt = Prompt::new(Purpose::Surveil)
        .count(u16::try_from(game.state.unstacked(looked).count()).unwrap_or(u16::MAX))
        .places(Place::Graveyard, Place::Top);
    game.state.look(game.sink, player, looked);
    let mut left = looked;
    while !left.is_empty() {
        let pick = prompt
            .most(u16::try_from(game.state.unstacked(left).count()).unwrap_or(u16::MAX))
            .part(Part::First);
        let Some(slot) = choices::pick_or_end(game, resolution, player, left, pick)? else {
            break;
        };
        left.remove(slot);
    }
    let selected = looked & !left;
    zones::move_all_by(game, player, selected, Zone::Graveyard, Reason::Effect)?;
    let buried = selected.filter(|slot| game.state.object(slot).zone() == Zone::Graveyard);
    if game.table.can(Capability::ReadsSurveilledGraveyard) && !buried.is_empty() {
        game.state.note_surveilled_this_turn(buried, player)?;
    }
    let top = order_on_top(game, resolution, player, left, prompt)?;
    // CR 701.25d: "An ability that triggers whenever a player surveils triggers after the
    // process described in rule 701.25a is complete, even if some or all of those actions
    // were impossible."
    let graveyard = L::Count::try_from_i64(i64::from(game.state.unstacked(buried).count()))
        .ok_or(Full::here())?;
    game.sink.note(Event::Surveil {
        player,
        top,
        graveyard,
    });
    game.state
        .flag_turn(game.table, TurnFlag::Surveiled, player);
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        crate::stack::trigger::player_acted(game.state, game.table, player, Act::Surveil)?;
    }
    Ok((buried, top))
}

/// [`Effect::Surveil`]: "[Player] surveils [count]." Later instructions can refer to the cards
/// put into the graveyard this way, and count those left on top ([`Amount::KeptOnTop`]).
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: Amount,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().count_amount(count)?;
    let mut buried = Bitboard::EMPTY;
    let mut kept = L::Count::ZERO;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        let (put, top) = surveil(game, resolution, player, count)?;
        buried |= put;
        kept = kept.checked_add(top).ok_or(Full::here())?;
    }
    run.keep_kept_on_top(kept);
    Ok(Outcome::acted_on(run.state(), buried))
}
