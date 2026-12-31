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

/// Each card is milled by itself, so it moves, and is seen to move, before the next one. Only a
/// card that reached the graveyard counts toward `most` or can be the `filter` card: one that a
/// replacement put elsewhere leaves the process running, to the end of the library.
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
    while run.state().count_objects(reached) < most {
        let milled = mill(run.game(), player, L::Count::from(1))?;
        if milled.is_empty() {
            break;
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
