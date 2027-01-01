//! The power and the toughness of a card that a permission lets a player cast from a library or a
//! graveyard, as its filter reads them.
//!
//! The power of a card in a graveyard is the one its own ability defines, not the printed star
//! (see [CR 604.3]): "Characteristic-defining abilities function in all zones."
//!
//! [CR 604.3]: https://yawgatog.com/resources/magic-rules/#R6043
//!
//! Implements: none. Reads the stats that the kernel keeps for the filters of permissions.

use vellum_card::{Filter, Stat, StatValue};
use vellum_kernel::Number as _;

use crate::card::Face;
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The power, or the toughness if `toughness`, of the card in `slot` as `face`: the object's own
/// ([`State::power`]) where that is the face it has now, and the printed one of any other face,
/// face-down ones included.
#[allow(
    clippy::disallowed_methods,
    reason = "asks whether the face is the one the object has"
)]
pub(super) fn stat_as<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    toughness: bool,
) -> i64 {
    let of_object = std::ptr::eq(s.copiable(slot).face(t), face);
    if toughness {
        if of_object {
            s.toughness(t, slot).to_i64()
        } else {
            face.toughness.map_or(0, i64::from)
        }
    } else if of_object {
        s.power(t, slot).to_i64()
    } else {
        face.power.map_or(0, i64::from)
    }
}

/// [`rule_change::accepts`] of the card in `slot` cast as `face`, whose power and toughness a part
/// of the filter may compare with a number ([`stat_as`]) or whose graveyard arrival this turn it
/// may check ([`Filter::GraveArrival`]).
pub(super) fn accepts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    filter: Filter,
    face: &Face,
    x: u64,
) -> bool {
    if let Filter::All(parts) = filter {
        (parts.iter()).all(|&part| accepts(s, t, player, slot, part, face, x))
    } else if let Filter::AnyOf(parts) = filter {
        (parts.iter()).any(|&part| accepts(s, t, player, slot, part, face, x))
    } else if let Filter::GraveArrival(arrival) = filter {
        s.graveyard_arrival_matches(slot, player, arrival)
    } else if let Filter::Stat {
        stat: stat @ (Stat::Power | Stat::Toughness),
        cmp,
        value: StatValue::Number(n),
    } = filter
    {
        let value = stat_as(s, t, slot, face, stat == Stat::Toughness);
        cmp.holds_wide(value, i64::from(n))
    } else {
        rule_change::accepts_cast(s, t, player, slot, filter, face, x)
    }
}
