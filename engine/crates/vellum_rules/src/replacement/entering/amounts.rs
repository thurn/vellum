//! The numbers a permanent enters the battlefield with: its starting loyalty, and the counters
//! that depend on what it would be or on the cards exiled to pay for it.
//!
//! Implements: none. Coordinates with its parent module, which declares the entering rules.

use vellum_card::Amount;
use vellum_kernel::query::Copiable;

use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{CountersIf, Entry};
use crate::state::State;
use crate::table::{Capability, GameTable};

/// `entry` without the counters an effect gives the permanent only if it is of some type
/// ([`Entry::counters_if`]), unless it would be one. See [CR 614.12]: "check the
/// characteristics of the permanent as it would exist on the battlefield, taking into account
/// replacement effects that have already modified how it enters the battlefield (see rule
/// 616.1), continuous effects from the permanent’s own static abilities that would apply to it
/// once it’s on the battlefield". So a card that is a creature card only outside the
/// battlefield gets none, and neither does a God whose controller's devotion is too low.
///
/// It runs before any other counter is added to `entry`, so it takes away only that effect's.
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(super) fn counters_if<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    controller: Seat,
    asked: CountersIf,
) -> Result<Entry<L>, Full> {
    let without = Entry {
        counters: None,
        additional: Default::default(),
        counters_if: None,
        ..entry
    };
    let as_it_enters = Entry {
        controller: Some(controller),
        ..without
    };
    let would_be = layers::entering::as_it_would_exist(s, t, slot, as_it_enters, copied)?;
    // The layers don't hold a mana cost, which only a copy effect changes (see CR 707.2).
    let values = super::entering_values(s, t, slot, as_it_enters, copied);
    let face = values.face(t);
    let cost_has_x = face.has_mana_cost && face.cost.x > 0;
    without.with_counters_of(t, &entry, asked, &would_be, cost_has_x)
}

/// The value of `amount`, a count of the cards exiled with the object in `slot`, as it enters
/// the battlefield. The other amounts of counters the card table accepts are read before this. The
/// object is still the spell, so the cards linked to it are the ones exiled to pay its cost,
/// which the permanent will count as exiled with it (see [CR 607.2q]): "The second ability
/// refers only to cards exiled to pay the cost of the spell that became that permanent." Only
/// a cost that pays with objects (delve) links cards to a spell, so a game without one counts
/// nothing, and an object that was not cast has nothing linked to it.
///
/// [CR 607.2q]: https://yawgatog.com/resources/magic-rules/#R6072q
#[cold]
#[inline(never)]
pub(super) fn exiled_to_pay<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    amount: Amount,
) -> Result<u8, Full> {
    if !t.can(Capability::PaysWithObjects) {
        return Ok(0);
    }
    crate::interpret::amount_through(s, t, slot, amount, None)
}

/// The loyalty the permanent entering with `face` starts with, `x` being the X of the spell it
/// was (see CR 107.3m), or 0 if no spell became it. A printed loyalty of X is that X, unless a
/// copy exception sets another number.
pub(super) fn starting_loyalty<L: Layout>(
    t: &GameTable,
    values: Copiable<L>,
    face: &crate::card::Face,
    x: L::Count,
) -> L::Count {
    if !face.loyalty_x {
        return values.starting_loyalty(t, face.loyalty.unwrap_or(0), x);
    }
    // An exception answers the same whatever the printed number is.
    let (none, one) = (
        values.starting_loyalty(t, 0, x),
        values.starting_loyalty(t, 1, x),
    );
    if none == one { none } else { x }
}
