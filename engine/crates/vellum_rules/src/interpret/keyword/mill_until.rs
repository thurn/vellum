//! "Mills a card, then repeats this process until a [filter] card or X cards have been put into
//! their graveyard this way, whichever comes first" ([`KeywordEffect::MillUntil`]).
//!
//! Implements: none. Repeats the mill of the parent module's instruction.
//!
//! [`KeywordEffect::MillUntil`]: vellum_card::KeywordEffect::MillUntil

use vellum_card::{Amount, Filter, Players};
use vellum_kernel::Number as _;

use crate::actions::mill::mill;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};
use crate::table::Capability;

/// How many mills in a row may leave the library as large as it was, for each card in it,
/// before the process is taken never to end.
const STALLED_PER_CARD: usize = 100;

/// Each card is milled by itself, so it moves, and is seen to move, before the next one. Only a
/// card that reached the graveyard counts toward `most` or can be the `filter` card: one that a
/// replacement put elsewhere leaves the process running, to the end of the library. One that stayed
/// in the library (shuffled back, or put on the bottom) does too, and where nothing but such cards
/// is left, the game is a draw: a loop nobody can stop (see CR 104.4b).
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    filter: &'static Filter,
    most: Amount,
) -> Result<Outcome<L>, Full> {
    let most = run.scene().count_amount(most)?;
    let mut reached = Bitboard::EMPTY;
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let mut stalled = 0;
    while run.state().count_objects(reached) < most {
        let held = run.state().library(player).len();
        if held == 0 {
            break;
        }
        let milled = mill(run.game(), player, L::Count::from(1))?;
        if run.state().library(player).len() < held {
            stalled = 0;
        } else {
            stalled += 1;
            if stalled > STALLED_PER_CARD * held {
                let game = run.game();
                crate::sba::reveal_face_down(game.state, game.sink);
                game.state.end_game(crate::decision::Outcome::Draw);
                break;
            }
        }
        let arrived = milled & run.state().zone(ZoneKey::Of(player, Zone::Graveyard));
        reached |= arrived;
        if !run.scene().passing(arrived, *filter).is_empty() {
            break;
        }
    }
    if run.game().table.can(Capability::ReadsKeptObjects) {
        run.keep_milled(reached);
    }
    Ok(Outcome::acted_on(run.state(), reached))
}
