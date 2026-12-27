//! What a noun says of two colors: "a spell that's both red and white", and "black and/or red
//! permanent" where permanents are counted.

use super::{Ctx, Kind, Noun};
use crate::filter::Filter;
use crate::render::words::{colors, list};
use crate::words::Words;

impl Ctx {
    /// Says "that's both red and white" of a spell that `filters` ask two colors of, in their
    /// order, and returns whether they do.
    pub(super) fn add_both_colors(
        &mut self,
        noun: &mut Noun,
        filters: &[Filter],
        kind: Kind,
    ) -> bool {
        let [Filter::ColorWords(first), Filter::ColorWords(second)] = filters else {
            return false;
        };
        if kind != Kind::Spell {
            return false;
        }
        let mut names = colors(first.read(&self.words));
        names.extend(colors(second.read(&self.words)));
        let both = list(&names, "and");
        noun.numbered_suffix(
            format!("that's both {both}"),
            format!("that are both {both}"),
        );
        true
    }
}

impl Noun {
    /// Joins the alternative colors of `filter` with "and/or", as Oracle text does where it
    /// counts what has either: "for each black and/or red permanent".
    pub(in crate::render) fn count_either_color(&mut self, filter: Filter, words: &Words) {
        let parts = if let Filter::All(parts) = &filter {
            *parts
        } else {
            std::slice::from_ref(&filter)
        };
        for part in parts {
            let Filter::AnyOf(alternatives) = part else {
                continue;
            };
            let names: Option<Vec<_>> = (alternatives.iter())
                .map(|alternative| match alternative {
                    Filter::ColorWords(set) => Some(colors(set.read(words))),
                    _ => None,
                })
                .collect();
            let Some(names) = names else {
                continue;
            };
            let names: Vec<String> = names.into_iter().flatten().collect();
            let either = list(&names, "or");
            for adjective in &mut self.adjectives {
                if *adjective == either {
                    *adjective = list(&names, "and/or");
                }
            }
        }
    }
}
