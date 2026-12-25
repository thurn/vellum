//! "Until this card is cast from exile" ([`Duration::UntilCastFromExile`]): the ability's own card,
//! exiled as its cost was paid, holds the effect while it stays in exile.
//!
//! Implements: none. Finds what a duration follows (see CR 611.2a).

use vellum_card::Objects;

use crate::interpret::Run;
use crate::layout::Layout;
use crate::state::{Duration, Zone};

/// The duration an effect of `duration` begins with, and for one until the card of the resolving
/// ability is cast from exile that card with the timestamp the effect's own is not before
/// ([`crate::state::State::hold_until_cast`]). A card that has left exile since the ability was
/// activated will never be cast from there as the same object (see CR 400.7), so the effect then has
/// no end.
#[inline]
pub(super) fn begins<L: Layout>(
    run: &Run<'_, '_, L>,
    duration: Duration,
) -> (Duration, Option<(L::Slot, u16)>) {
    if duration == Duration::UntilCastFromExile {
        held_by(run)
    } else {
        (duration, None)
    }
}

#[cold]
#[inline(never)]
fn held_by<L: Layout>(run: &Run<'_, '_, L>) -> (Duration, Option<(L::Slot, u16)>) {
    let card = (run.scene()).objects(Objects::ThisIn(Zone::Exile)).sole();
    card.map_or((Duration::Indefinite, None), |card| {
        let since = run.state().next_timestamp();
        (Duration::UntilCastFromExile, Some((card, since)))
    })
}
