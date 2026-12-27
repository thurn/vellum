//! Which filters a ban on countering spells on the stack can be read with.
//!
//! Implements: none. Classifies rule changes described by card definitions.

use vellum_card::{Governed, Objects};

use super::super::spell::of_a_spell_on_the_stack;
use super::super::{Unchecked, of_a_spells_characteristics};

pub(super) fn of_spells(what: Governed) -> Result<(), Unchecked> {
    let supported = if let Governed::Counter(Objects::All { filter, .. }) = what {
        of_a_spell_on_the_stack(filter)
    } else if let Governed::CounterBy {
        objects: Objects::All { filter, .. },
        by,
    } = what
    {
        of_a_spells_characteristics(filter) && of_a_spells_characteristics(by)
    } else {
        false
    };
    supported.then_some(()).ok_or(Unchecked::Filter)
}
