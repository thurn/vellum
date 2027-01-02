//! The power and toughness that an ability of a permanent sets as it enters, among its copiable
//! values.
//!
//! Implements: none. The parent module declares the copiable values (see CR 707.2).

use super::Copiable;
use super::additions::{Addition, DefinedStat};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::table::GameTable;

impl<L: Layout> Copiable<L> {
    /// These values with a power and a toughness of `power` and `toughness`, in place of any they had,
    /// as an ability that sets both as its permanent enters makes them (see CR 707.2). The two that such
    /// an ability set before are replaced, so that a copy of a copy of such a permanent, each of which
    /// sets its own, takes no more room.
    ///
    /// # Errors
    ///
    /// [`Full`] past what the layout holds ([`Layout::Additions`]).
    #[cold]
    #[inline(never)]
    pub fn with_defined_pt(
        mut self,
        t: &GameTable,
        power: i64,
        toughness: i64,
    ) -> Result<Copiable<L>, Full> {
        let defined = [
            Addition::defined(DefinedStat::Power, power)?,
            Addition::defined(DefinedStat::Toughness, toughness)?,
        ];
        let last = self.last_pt_exception(t).map(|(place, _, _)| place);
        let is = |place: usize, stat| {
            (self.additions.as_ref().get(place).copied().flatten())
                .and_then(Addition::defined_value)
                .is_some_and(|(of, _)| of == stat)
        };
        if let Some(at) = last.and_then(|last| last.checked_sub(1))
            && is(at, DefinedStat::Power)
            && is(at + 1, DefinedStat::Toughness)
        {
            for (i, addition) in defined.into_iter().enumerate() {
                self.additions.as_mut()[at + i] = Some(addition);
            }
            return Ok(self);
        }
        self.with_addition(defined[0])?.with_addition(defined[1])
    }
}
