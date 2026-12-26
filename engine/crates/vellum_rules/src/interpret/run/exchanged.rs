//! [`vellum_card::Effect::ExchangeZones`]: the cards of two zones change places.
//!
//! Implements: CR 701.12d

use vellum_card::ExchangeZones;

use super::Run;
use crate::card::Stop;
use crate::interpret::Outcome;
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::state::ZoneKey;
use crate::zones;

/// "Exchange your hand and graveyard"
/// ([CR 701.12d](https://yawgatog.com/resources/magic-rules/#R70112d)): "These spells and
/// abilities work the same as other 'exchange' spells and abilities, except they can exchange
/// the cards only if all the cards are owned by the same player, and they can exchange the
/// cards even if one zone is empty." Both sets of cards are read before either moves. The cards
/// of `second` leave first, so that a graveyard never holds both sets, and no event is ended
/// between the moves, so "one or more" abilities see one event. The outcome is every card
/// exchanged.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    exchange: ExchangeZones,
) -> Result<Outcome<L>, Stop> {
    let ExchangeZones {
        player,
        first,
        second,
    } = exchange;
    let mut all = crate::bitboard::Bitboard::EMPTY;
    for player in run.in_turn_order(player) {
        let theirs_first = run.state().zone(ZoneKey::Of(player, first));
        let theirs_second = run.state().zone(ZoneKey::Of(player, second));
        zones::move_all_by(run.game(), player, theirs_second, first, Reason::Effect)?;
        zones::move_all_by(run.game(), player, theirs_first, second, Reason::Effect)?;
        all |= theirs_first | theirs_second;
    }
    Ok(Outcome::acted_on(run.state(), all))
}
