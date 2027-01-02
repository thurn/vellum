//! Facing a dilemma: a player chooses one or more modes for a spell or ability ([CR 700.17]).
//!
//! Implements: CR 700.17
//!
//! [CR 700.17]: https://yawgatog.com/resources/magic-rules/#R70017

use vellum_card::{Act, ModePicks, Span};
use vellum_kernel::Number as _;

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::EventKind;
use crate::stack::trigger::player_acted;
use crate::state::{Count, State};
use crate::table::GameTable;

/// Raises [`Act::FacesDilemma`] for `player`, who just chose the modes `picks` of the spell or
/// ability on top of the stack, its controller or an opponent it asks, and counts the dilemma for the turn
/// ([`Count::DilemmasFaced`]) where a card asks how many there were.
///
/// It is one dilemma however many modes were chosen, and none if no mode was ([CR 700.17]): "A
/// player faces a dilemma whenever they choose one or more modes for a spell or ability." The
/// modes a player is told to choose at random are chosen too. A copy of a spell or ability keeps
/// the modes of the original (see CR 707.10), so nobody chooses them and the copy path never
/// asks.
///
/// The abilities trigger here, before the targets are chosen and the costs are paid, so the
/// ability of a permanent that is then sacrificed for the spell has triggered already. They go on
/// the stack once the spell is cast (see CR 603.3), and so resolve before it.
///
/// [CR 700.17]: https://yawgatog.com/resources/magic-rules/#R70017
#[inline]
pub(super) fn face<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    picks: ModePicks,
) -> Result<(), Full> {
    if picks.is_empty() || !asks_dilemma(t) {
        return Ok(());
    }
    let waiting = s.triggers().len();
    let before = s.counted(t, Count::DilemmasFaced, Span::ThisTurn, player);
    player_acted(s, t, player, Act::FacesDilemma)?;
    let after = s.counted(t, Count::DilemmasFaced, Span::ThisTurn, player);
    let added = after.checked_sub(before).unwrap_or(L::Count::ZERO);
    s.note_cast_raised(waiting, Count::DilemmasFaced, player, added)
}

/// Whether a card of the game may trigger on a dilemma, as one that listens for acts may, or reads
/// how many a player faced this turn. Any other game pays this test alone.
#[inline]
fn asks_dilemma(t: &GameTable) -> bool {
    t.listens_anywhere().hears(EventKind::Acted)
        || t.tally_place(Count::DilemmasFaced, Span::ThisTurn)
            .is_some()
}
