//! "Return that exiled card to the battlefield under its owner's control tapped with the noted number
//! and kind of counters on it" ([`vellum_card::Bring::ReturnNoted`]).
//!
//! Implements: none. Returns cards with the counters that an effect noted as it exiled them.

use vellum_card::PutOnto;

use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Entry;
use crate::state::Zone;

/// Returns the card that `put` names, or each card of what was a merged permanent, tapped if `put` says so, with the counters it kept as it was
/// exiled ([`State::noted_counters`](crate::state::State::noted_counters)): they are on it as it
/// enters. A card that has left exile since is another object and kept none. The outcome is the
/// permanent it is.
#[cold]
#[inline(never)]
pub(crate) fn return_noted<L: Layout>(
    run: &mut Run<'_, '_, L>,
    put: &PutOnto,
) -> Result<Outcome<L>, Full> {
    let controller = match put.under {
        Some(players) => match run.scene().players(players).sole() {
            Some(player) => Some(player),
            None => return Ok(Outcome::NOTHING),
        },
        None => None,
    };
    let arrival = put.arrival();
    let counters = super::arrival::counters(run, arrival)?;
    let mut entry = Entry {
        controller,
        ..super::arrival::entry(arrival, counters)
    };
    let cards = run.elsewhere_than(put.objects, Zone::Battlefield);
    let game = run.game();
    crate::replacement::enters_with_noted(game.state, game.sink, cards, &mut entry)?;
    super::onto_battlefield(run, put.objects, entry)
}
