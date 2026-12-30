//! What the card table refuses of a change to the name of an object.

use super::super::{Checked, Malformed};
use crate::continuous::{LayerSpec, Modification};
use crate::effect::Objects;

/// Whether a static ability may set the name `name`. The state reads a name through the
/// permanents themselves ([`Modification::SetName`]), so one ability says it of its own
/// permanent or of what it is attached to, always.
pub(in crate::check) const fn names(layer: &LayerSpec, name: &str) -> Checked {
    if matches!(layer.affected, Objects::This | Objects::AttachedTo)
        && layer.condition.is_none()
        && !name.is_empty()
    {
        Ok(())
    } else {
        Err(Malformed::NameOrControl)
    }
}

/// Whether a static ability may set the name its permanent last chose, as [`names`] says of a
/// printed one: in place of the names the object had.
pub(in crate::check) const fn last_chosen_name(
    layer: &LayerSpec,
    modification: &Modification,
) -> Checked {
    if matches!(modification, Modification::Chosen { set: true, .. }) {
        names(layer, "the last chosen name")
    } else {
        Err(Malformed::ChosenColor)
    }
}
