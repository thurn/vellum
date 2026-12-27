//! The object an arriving permanent is linked to, and what a copy takes with it as it enters.
//!
//! Implements: none. Carries links and copied memories to where the permanent arrives.

use vellum_kernel::memos::{Inherited, Link};

use super::Entry;
use crate::layout::{Layout, Small};

/// The object an ability of an arriving permanent is linked to, recorded before anything reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum EntryLink<L: Layout = Small> {
    #[default]
    None,
    /// The permanent this card was as craft exiled it, whose exiled cards are then exiled with
    /// this permanent (see CR 702.167c). For a token, the permanent whose cost exiled the cards it
    /// takes abilities from, which it shares them with.
    Exiled(Link<L>),
    /// The permanent that created the token whose ability names it (see CR 201.5a), which the
    /// permanent remembers ([`vellum_kernel::memos::Memo::CreatedBy`]).
    Creator(Link<L>),
}

impl<L: Layout> Entry<L> {
    /// This entry of an object that copies a permanent and takes `inherited` from it, in place of
    /// the creator an earlier copy gave it.
    #[must_use]
    pub(crate) fn inheriting(self, inherited: Inherited<L>) -> Entry<L> {
        let link = match (inherited.creator, self.link) {
            (Some(creator), _) => EntryLink::Creator(creator),
            (None, EntryLink::Creator(_)) => EntryLink::None,
            (None, link @ (EntryLink::None | EntryLink::Exiled(_))) => link,
        };
        let x = inherited.x;
        Entry { link, x, ..self }
    }

    /// This entry of an object that enters as a copy of a permanent and takes `inherited` from it.
    /// It keeps its own X where the copy takes none, unless the copy's is 0 all the same
    /// (`replaces_x`).
    #[must_use]
    pub(in crate::replacement) fn copying(
        self,
        inherited: Inherited<L>,
        replaces_x: bool,
    ) -> Entry<L> {
        let x = if replaces_x || !vellum_kernel::Number::is_zero(inherited.x) {
            inherited.x
        } else {
            self.x
        };
        self.inheriting(Inherited { x, ..inherited })
    }
}
