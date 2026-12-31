//! The names that stickers and effects gave an object, kept with what is remembered of it once it
//! has left: they are no copiable values, so those alone would say its printed name.
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use std::fmt::Debug;
use std::hash::Hash;

use super::{DepartedSpell, LastKnown};
use crate::filter::Names;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The changed names kept with a departed object or a spell that was cast, which only `Large` can
/// hold ([`Layout::ChangedNames`]): few games change a name, and one that does goes on in `Large`
/// once a renamed object has to be remembered.
pub trait ChangedNames: Copy + Debug + Default + Eq + Hash + Send + Sync + 'static {
    /// The names kept, none where no sticker or effect had changed them.
    fn names(self) -> Names;

    /// Keeps `names`.
    ///
    /// # Errors
    ///
    /// In a layout that holds none, unless there are none.
    fn keep(names: Names) -> Result<Self, Full>;
}

impl ChangedNames for () {
    fn names(self) -> Names {
        Names::default()
    }

    fn keep(names: Names) -> Result<(), Full> {
        if names.is_empty() {
            Ok(())
        } else {
            Err(Full::here())
        }
    }
}

impl ChangedNames for Names {
    fn names(self) -> Names {
        self
    }

    fn keep(names: Names) -> Result<Names, Full> {
        Ok(names)
    }
}

impl<L: Layout> LastKnown<L> {
    /// The names the object had as it left (see CR 608.2h), as [`State::names_of`] read them.
    pub fn names(&self, t: &GameTable) -> Names {
        (self.changed_names.names()).or_own(|| self.copiable.names(t))
    }
}

impl<L: Layout> DepartedSpell<L> {
    /// The names the spell had as it left the stack (see CR 608.2h).
    pub fn names(&self, t: &GameTable) -> Names {
        (self.changed_names.names()).or_own(|| self.copiable.names(t))
    }
}

impl<L: Layout> State<L> {
    /// The names that stickers and effects give the object in `slot`, to keep with what is
    /// remembered of it ([`State::names_by_effects`]). Nothing in a game that can't change a name.
    pub(crate) fn names_to_keep(
        &self,
        t: &GameTable,
        slot: L::Slot,
    ) -> Result<L::ChangedNames, Full> {
        L::ChangedNames::keep(self.names_by_effects(t, slot))
    }
}
