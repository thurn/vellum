//! What a filter says of the counters on an object: "with a +1/+1 counter on it" and "with three or
//! more level counters on it".

use super::Noun;
use crate::filter::Filter;
use crate::render::words::{number, with_article};

/// Adds the words of a filter that asks for counters, which agree with the number of the noun.
pub(super) fn add(noun: &mut Noun, filter: Filter) {
    if let Filter::WithCounter(Some(kind)) = filter {
        let name = kind.name();
        noun.numbered_suffix(
            format!("with {} counter on it", with_article(name)),
            format!("with {name} counters on them"),
        );
    } else if let Filter::CountersAtLeast(kind, n) = filter {
        let counters = format!("with {} or more {} counters on", number(n), kind.name());
        noun.numbered_suffix(format!("{counters} it"), format!("{counters} them"));
    } else {
        noun.numbered_suffix(
            "with a counter on it".to_owned(),
            "with counters on them".to_owned(),
        );
    }
}
