//! The rules text of a copy exception's supertypes, and of the exception only a creature has.

use super::super::Ctx;
use crate::Supertypes;
use crate::effect::CopyChange;
use crate::index::ExceptIx;

/// "It's legendary", or "it's legendary and snow in addition to its other types".
pub(super) fn given_supertypes(set: Supertypes, is: &str, possessive: &str) -> String {
    let named = super::super::words::supertypes(set);
    if named.len() > 1 {
        format!(
            "{is} {} in addition to {possessive} other types",
            super::super::words::list(&named, "and")
        )
    } else {
        format!("{is} {}", named.join(" "))
    }
}

impl Ctx {
    /// "If it's a creature, it enters with two additional +1/+1 counters on it and has
    /// changeling" ([`CopyChange::IfCreature`]).
    pub(super) fn creature_exception(
        &mut self,
        except: ExceptIx,
        counter: crate::CounterKind,
        count: u8,
    ) -> String {
        let then: &[CopyChange] = self
            .face
            .and_then(|face| face.excepts.get(except.index()))
            .map_or(&[], |exception| exception.0);
        let mut said = format!(
            "if it's a creature, it enters with {} additional {} counters on it",
            super::super::words::number(count),
            counter.name()
        );
        for &change in then {
            let what = self.copy_change(change, false);
            said.push_str(" and ");
            said.push_str(what.strip_prefix("it ").unwrap_or(&what));
        }
        said
    }
}
