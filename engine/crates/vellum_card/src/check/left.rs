//! What a filter may ask of what an instruction took from the battlefield.

use super::{Checked, Scope, costs};
use crate::filter::Filter;

impl Scope<'_> {
    /// Whether `filter` asks of what an instruction destroyed, sacrificed or exiled only what
    /// [`costs::paid_kind`] may, whether it was a token and who controlled it, which its last-known
    /// information holds too ([`crate::Amount::DestroyedMatching`], see CR 608.2h).
    pub(super) const fn left_kind(self, filter: &Filter) -> Checked {
        if let Filter::Token = filter {
            return Ok(());
        }
        if let Filter::Whose(players) = filter {
            return self.players(players);
        }
        if let Filter::Not(filter) = filter {
            return self.left_kind(filter);
        }
        let (Filter::All(filters) | Filter::AnyOf(filters)) = filter else {
            return costs::paid_kind(filter);
        };
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.left_kind(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }
}
