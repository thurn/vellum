//! What a static ability's continuous effect may name as the objects it affects.

use super::{ChosenKind, LayerSpec};
use crate::effect::Objects;
use crate::filter::Filter;

impl LayerSpec {
    /// Whether what it affects is something only a resolution can name. "Lands your opponents
    /// control with the chosen name" is not: the layers read the name its permanent chose as it
    /// entered ([`ChosenKind::CardName`]).
    pub(super) const fn affected_needs_a_resolution(&self) -> bool {
        let Objects::All {
            filter: Filter::All(filters),
            ..
        } = self.affected
        else {
            return self.affected.needs_a_resolution();
        };
        let mut i = 0;
        while i < filters.len() {
            if !matches!(filters[i], Filter::Chosen(ChosenKind::CardName))
                && filters[i].needs_a_resolution()
            {
                return true;
            }
            i += 1;
        }
        false
    }
}
