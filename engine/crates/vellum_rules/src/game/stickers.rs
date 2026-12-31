//! The sticker sheets each player plays with, chosen before the game begins ([CR 123.2a]): "Each
//! player playing with sticker sheets reveals all of their sticker sheets and chooses three of them
//! at random."
//!
//! A game whose players brought no sheets never comes here, so it draws nothing from the game's
//! randomness.
//!
//! Implements: CR 123.2
//!
//! [CR 123.2a]: https://yawgatog.com/resources/magic-rules/#R1232a

use vellum_card::SheetId;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// How many sheets a player plays with, at most.
const PLAYED: usize = 3;

/// Gives each player, in turn order, the sheets they play with: three of those they brought, chosen
/// at random, or all of them if there are no more than three. Those are a limited player's own
/// choice (see [CR 123.2b]): "each player chooses up to three sticker sheets from among those in
/// the sealed products they opened and reveals them." A player who has sheets already keeps them.
///
/// [CR 123.2b]: https://yawgatog.com/resources/magic-rules/#R1232b
#[cold]
#[inline(never)]
pub(crate) fn choose_sheets<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    // The cards of a shared deck have no owner, and only an owner's objects take their stickers.
    if s.shares_zones() {
        return Ok(());
    }
    for player in super::start::turn_order(s) {
        if s.sheets(player).next().is_some() {
            continue;
        }
        let mut brought: Vec<SheetId> = t.registered_sheets(player).to_vec();
        if brought.len() <= PLAYED {
            for sheet in brought {
                s.give_sheet(player, sheet)?;
            }
            continue;
        }
        for _ in 0..PLAYED {
            let last = u32::try_from(brought.len() - 1).map_err(|_| Full::here())?;
            let at = crate::chance::random_number(s, sink, player, 0, last)?;
            s.give_sheet(player, brought.remove(at as usize))?;
        }
    }
    Ok(())
}
