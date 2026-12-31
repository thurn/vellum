//! What a resolving instant or sorcery remembers of its X, which counts toward its mana value until
//! it leaves the stack (see CR 202.3e), for the protection from a mana value that prevents its
//! damage.
//!
//! Implements: none. Protection is in `crate::replacement::protection`.

use vellum_kernel::memos::Memo;

use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{StackEntry, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;

/// Whether `entry` is a spell with an X that some protection in the game may read. A batch of
/// copies has no object for each to remember it, so they resolve one at a time.
#[inline]
pub(super) fn matters<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::ClassProtection) && entry.x != L::Count::ZERO && entry.spell().is_some()
}

/// Has the resolving spell of `entry` remember its X ([`Memo::X`]). Its stack entry is gone by the
/// time it deals damage. The memo ends as the spell leaves the stack.
#[cold]
#[inline(never)]
pub(super) fn remember<L: Layout>(s: &mut State<L>, entry: &StackEntry<L>) -> Result<(), Full> {
    match entry.spell() {
        Some(spell) => s.remember(spell.slot, Memo::X(entry.x)),
        None => Ok(()),
    }
}
