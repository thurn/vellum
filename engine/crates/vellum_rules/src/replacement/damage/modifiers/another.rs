//! "Another" in what may be the source of the damage a replacement changes: a filter read
//! without a resolution cannot say which permanent is left out.
//!
//! Implements: none. The damage modifiers apply what this reads.

use vellum_card::{Filter, Objects};

use crate::layout::Layout;
use crate::state::{ObjectRef, State};

/// "Another red source you control": any source but the permanent with the ability.
const THAN_THIS: Filter = Filter::Not(&Filter::OneOf(&Objects::This));

/// "Another creature", of damage to what the permanent with the ability is attached to: any
/// source but that one.
const THAN_HOST: Filter = Filter::Not(&Filter::OneOf(&Objects::AttachedTo));

/// Whether `part` of a source filter is one that [`leaves_in`] reads.
pub(super) fn says(part: Filter) -> bool {
    part == THAN_THIS || part == THAN_HOST
}

/// Whether a source filter of `parts` says "another".
pub(super) fn is_said_by(parts: &[Filter]) -> bool {
    parts.iter().any(|&part| says(part))
}

/// Whether the "another" among `parts`, of the ability of the permanent in `slot`, leaves
/// `source` in.
pub(super) fn leaves_in<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    parts: &[Filter],
    source: ObjectRef<L>,
) -> bool {
    let this = parts.contains(&THAN_THIS) && source == s.object_ref(slot);
    let host = parts.contains(&THAN_HOST) && s.object(slot).attached_to() == Some(source.slot);
    !this && !host
}
