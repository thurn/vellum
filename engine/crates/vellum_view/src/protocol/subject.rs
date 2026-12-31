//! The one object a question is about, which its words name.

use vellum_engine::card::Purpose;
use vellum_engine::{Decision, Layout, SlotId as _};

/// Whether a question names the one object it is about ([`one_subject`]).
pub(super) fn names_its_subject<L: Layout>(d: &Decision<L>) -> bool {
    matches!(d.prompt.purpose, Purpose::MayDamage | Purpose::Sector)
        || d.prompt.labelled_attacker().is_some()
}

/// The one object a question is about: the attacker that receives a label, or the object the
/// decision names.
pub(super) fn one_subject<L: Layout>(d: &Decision<L>) -> Option<L::Slot> {
    match d.prompt.labelled_attacker() {
        Some(number) => Some(L::Slot::from_index(usize::from(number))),
        None => d.about.one_per_stack().sole(),
    }
}
