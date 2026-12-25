//! Filters a card file writes as a function.

use super::Filter;
use crate::counter::CounterKind;

/// [`Filter::WithCounter`] of one kind: "with a [kind] counter on it", as Dauthi Voidwalker's
/// "card with a void counter on it" and Aquastrand Spider's "creature with a +1/+1 counter on
/// it".
pub const fn with_counter(kind: CounterKind) -> Filter {
    Filter::WithCounter(Some(kind))
}

/// [`Filter::WithCounter`] of any kind: "with a counter on it", and under [`Filter::Not`],
/// Heartless Act's "with no counters on it".
pub const fn with_any_counter() -> Filter {
    Filter::WithCounter(None)
}

/// [`Filter::ColorCount`] of 2: "that's exactly two colors", as Niv-Mizzet, Supreme says.
pub const fn two_colors() -> Filter {
    Filter::ColorCount(2)
}
