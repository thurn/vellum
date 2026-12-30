//! The rules text of a copy exception's supertypes, and of the exceptions that depend on whether
//! the copy is a creature.

use super::super::Ctx;
use crate::Supertypes;
use crate::effect::CopyChange;
use crate::index::ExceptIx;
use crate::render::words::with_article;

/// Whether a created copy with `changes` and `arrival` puts "tapped and attacking" before
/// "token that's a copy of ...".
pub(super) fn tapped_attacking_before(
    of: crate::effect::Objects,
    changes: &[CopyChange],
    arrival: crate::effect::Arrival,
    count: crate::effect::Amount,
    has_pt: bool,
) -> bool {
    arrival.attacking.is_some()
        && (super::copies_each_exiled(of)
            || (!changes.is_empty()
                && !has_pt
                && arrival.tapped
                && arrival.counters.is_empty()
                && count == crate::effect::Amount::Fixed(1)
                && arrival.attacking
                    == Some(crate::effect::Attacking::Players(
                        crate::effect::Defenders::EachOpponent,
                    ))))
}

/// "It's a Synth artifact creature in addition to its other types" (or plural), folding a
/// subtype addition and the card-types addition right after it into one clause.
pub(super) fn subtype_and_card_types(
    subtype: crate::Subtype,
    types: crate::Types,
    plural: bool,
) -> String {
    if plural {
        let types = super::super::words::plural_types(types);
        format!(
            "they're {} {types} in addition to their other types",
            subtype.name()
        )
    } else {
        let types = super::super::words::types(types).join(" ");
        let what = with_article(&format!("{} {types}", subtype.name()));
        format!("it's {what} in addition to its other types")
    }
}

impl Ctx {
    /// The `except` clauses for created token copies, folding consecutive subtype and card-type
    /// additions into one clause and omitting power/toughness already stated before "token".
    pub(super) fn created_exceptions(
        &mut self,
        changes: &[CopyChange],
        skip_pt: bool,
        plural: bool,
    ) -> Vec<String> {
        if let Some(whole) = self.totals_and_kind(changes) {
            return vec![whole];
        }
        let mut exceptions = Vec::new();
        let mut rest = changes;
        while let [first, after @ ..] = rest {
            if (skip_pt && matches!(first, CopyChange::PowerToughness(..)))
                || matches!(first, CopyChange::IfNotCreature(_))
            {
                rest = after;
            } else if let (
                CopyChange::AddSubtype(sub),
                [CopyChange::AddCardTypes(types), tail @ ..],
            ) = (*first, after)
            {
                exceptions.push(subtype_and_card_types(sub, *types, plural));
                rest = tail;
            } else if let [CopyChange::WithoutSoulbond, tail @ ..] = after
                && matches!(first, CopyChange::AddKeywords(_))
            {
                let loses = if plural { "lose" } else { "loses" };
                let has = self.copy_change(*first, plural);
                exceptions.push(format!("{has} and {loses} soulbond"));
                rest = tail;
            } else {
                exceptions.push(self.copy_change(*first, plural));
                rest = after;
            }
        }
        exceptions
    }
}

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

/// The words for a name the exceptions begin with, and the exceptions after it: "its name is
/// Mishra's Warform and" before "it's a 4/4 Construct artifact creature in addition to ...".
pub(super) fn name_first(changes: &[CopyChange]) -> (String, &[CopyChange]) {
    match changes {
        [CopyChange::Name(name), rest @ ..] => (format!("its name is {name} and "), rest),
        _ => (String::new(), changes),
    }
}

/// The exceptions of a permanent that enters as a copy, as one phrase. One about the copy's size is
/// set off by a comma, as Oracle sets it, and a condition on one is set off after the "and": "and,
/// if it's a creature, ...". "It's an artifact" says by itself that it has no other card type, since
/// one that keeps them is an artifact "in addition to its other types". One that also says what
/// the copy has, "it's a Vehicle artifact with crew 3", says so in full.
pub(super) fn entering(clauses: &[String]) -> String {
    let clauses: Vec<String> = (clauses.iter())
        .map(|clause| {
            if clause.contains(" with ") {
                clause.clone()
            } else {
                clause.replace(" and it loses all other card types", "")
            }
        })
        .collect();
    joined(&clauses)
        .replace(
            " and its power and toughness",
            ", and its power and toughness",
        )
        .replace(" and if it's a creature", " and, if it's a creature")
}

/// The clauses of an exception, as one phrase: "it's a 4/4 and it has haste". Three or more that begin
/// with what the copy isn't are a list with one subject, as Oracle writes them: "it isn't legendary,
/// is an artifact in addition to its other types, and has myriad".
pub(super) fn joined(clauses: &[String]) -> String {
    if let [first, middle @ .., last] = clauses
        && !middle.is_empty()
        && first == "it isn't legendary"
        && let Some(last) = without_subject(last)
        && let Some(middle) = (middle.iter())
            .map(|clause| without_subject(clause))
            .collect::<Option<Vec<_>>>()
    {
        return format!("{first}, {}, and {last}", middle.join(", "));
    }
    clauses.join(" and ")
}

/// "Is an artifact" of "it's an artifact", and "has myriad" of "it has myriad".
fn without_subject(clause: &str) -> Option<String> {
    let is = clause
        .strip_prefix("it's ")
        .map(|what| format!("is {what}"));
    is.or_else(|| Some(format!("has {}", clause.strip_prefix("it has ")?)))
}
