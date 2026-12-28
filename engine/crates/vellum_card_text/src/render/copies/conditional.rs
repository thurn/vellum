//! The rules text of a copy exception's supertypes, and of the exceptions that depend on whether
//! the copy is a creature.

use super::super::Ctx;
use crate::Supertypes;
use crate::effect::CopyChange;
use crate::index::ExceptIx;
use crate::render::words::with_article;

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

    /// "If the token isn't a creature, it becomes a 2/2 Robot Villain creature in addition to
    /// its other types" ([`CopyChange::IfNotCreature`]), of `what` the condition is about.
    pub(super) fn noncreature_exception(&mut self, what: &str, except: ExceptIx) -> String {
        let then: &[CopyChange] = self
            .face
            .and_then(|face| face.excepts.get(except.index()))
            .map_or(&[], |exception| exception.0);
        let mut pt = String::new();
        let mut subtypes = Vec::new();
        for &change in then {
            match change {
                CopyChange::PowerToughness(p, t) => pt = format!("{p}/{t} "),
                CopyChange::AddSubtype(subtype) => subtypes.push(subtype.name()),
                _ => {}
            }
        }
        subtypes.push("creature");
        let becomes = with_article(&format!("{pt}{}", subtypes.join(" ")));
        format!("if {what} isn't a creature, it becomes {becomes} in addition to its other types")
    }
}

/// `copy`, "you may have this enter as a copy of ...", with the counters it enters with by the
/// types it would have: "except it enters with an additional +1/+1 counter on it if it's a
/// creature, it enters with an additional loyalty counter on it if it's a planeswalker, and it
/// isn't legendary". `copy` may end in its other exceptions already.
pub(in crate::render) fn with_type_counters(
    copy: String,
    counters: &[(crate::CounterKind, crate::Types)],
) -> String {
    if counters.is_empty() {
        return copy;
    }
    let mut said: Vec<String> = counters
        .iter()
        .map(|&(kind, types)| {
            let what = if types == crate::Types::PLANESWALKER {
                "a planeswalker"
            } else {
                "a creature"
            };
            let counter = with_article(&format!("additional {} counter", kind.name()));
            format!("it enters with {counter} on it if it's {what}")
        })
        .collect();
    let (copy, others) = match copy.split_once(", except ") {
        Some((copy, others)) => (copy.to_owned(), Some(others.to_owned())),
        None => (copy, None),
    };
    said.extend(others);
    format!(
        "{copy}, except {}",
        crate::render::words::list(&said, "and")
    )
}
