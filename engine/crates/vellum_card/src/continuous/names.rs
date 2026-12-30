//! What a [`Modification`] does to the names of the object it affects.

use super::{ChosenKind, Modification};

impl Modification {
    /// Whether it sets the name of the object it affects: a printed one, or the name its source
    /// last chose ([`Modification::Chosen`] of a card name).
    pub const fn names(&self) -> bool {
        matches!(
            self,
            Modification::SetName(_)
                | Modification::Chosen {
                    kind: ChosenKind::CardName,
                    ..
                }
        )
    }

    /// The name it gives the object it affects, if it sets a printed one
    /// ([`Modification::SetName`]).
    pub const fn sets_name(&self) -> Option<&'static str> {
        if let Modification::SetName(name) = self {
            Some(name)
        } else {
            None
        }
    }

    /// The cards whose names it adds to those of the object it affects, if it adds any
    /// ([`Modification::AllNames`]).
    pub const fn adds_all_names(&self) -> Option<&'static crate::Filter> {
        if let Modification::AllNames(cards) = self {
            Some(cards)
        } else {
            None
        }
    }
}
