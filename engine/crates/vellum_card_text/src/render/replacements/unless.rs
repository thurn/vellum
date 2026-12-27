//! What "enters tapped unless you control" asks for: "three or more other Islands", "a Plains or an
//! Island".

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::{number, with_article};
use crate::characteristics::{Subtype, Supertypes};
use crate::filter::Filter;

/// Whether `filter` asks for a basic land type
/// ([CR 305.6](https://yawgatog.com/resources/magic-rules/#R3056)): "The basic land types are
/// Plains, Island, Swamp, Mountain, and Forest."
fn is_basic_land(filter: Filter) -> bool {
    [
        Subtype::Plains,
        Subtype::Island,
        Subtype::Swamp,
        Subtype::Mountain,
        Subtype::Forest,
    ]
    .iter()
    .any(|&kind| filter == Filter::Subtype(kind))
}

impl Ctx {
    /// What "enters tapped unless you control" asks for. Oracle text says "other" of a count
    /// of two or more and "a" of one: "three or more other Islands", "an Island". It leaves
    /// "other" out of "two or more basic lands": the entering land is never one of them.
    pub(super) fn controlled(&mut self, n: u8, filter: Filter) -> String {
        let kind = Kind::Permanent;
        let noun = self.noun(filter, kind);
        if let (1, Filter::AnyOf(each)) = (n, filter)
            && each.iter().all(|&one| is_basic_land(one))
        {
            // "Unless you control a Plains or an Island": each kind takes its article.
            let each: Vec<String> = each
                .iter()
                .map(|&one| with_article(&self.noun(one, kind).singular(kind)))
                .collect();
            return super::super::words::list(&each, "or");
        }
        let basic = matches!(filter, Filter::All(parts)
            if parts.contains(&Filter::Supertypes(Supertypes::BASIC)));
        if n == 1 {
            with_article(&noun.singular(kind))
        } else {
            let other = if basic { "" } else { "other " };
            format!("{} or more {other}{}", number(n), noun.plural(kind))
        }
    }
}
