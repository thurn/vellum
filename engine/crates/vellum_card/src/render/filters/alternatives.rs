//! Alternatives that read as one phrase rather than a list of nouns: "with power or toughness 2
//! or less", "with a basic land type", "a green or white creature" and "an attacking or
//! blocking creature".

use super::{Ctx, Kind, Noun, in_stack};
use crate::BasicLandTypes;
use crate::effect::{Comparison, Objects};
use crate::filter::{Filter, Stat};
use crate::render::words::{colors, list, plural, with_article};

/// "Other": every object but this one.
const OTHER: Filter = Filter::Not(&Filter::OneOf(&Objects::This));

/// Whether `filter` says "other" among what else it says.
pub(super) fn leaves_out_this(filter: Filter) -> bool {
    matches!(filter, Filter::All(parts) if parts.contains(&OTHER))
}

impl Ctx {
    /// One of several alternatives as a noun phrase of its own. An alternative that leaves out
    /// this object says "other": "another creature you control or a land you control".
    pub(super) fn alternative(&mut self, filter: Filter, kind: Kind) -> Noun {
        let Filter::All(parts) = filter else {
            return self.noun(filter, kind);
        };
        // "A creature you control or a creature spell you control".
        if kind == Kind::Permanent && in_stack(filter) {
            let mut noun = self.noun(filter, Kind::Spell);
            let mut words = vec![list(&noun.kinds, "or")];
            words.retain(|word| !word.is_empty());
            words.push("spell".to_owned());
            noun.kinds = vec![words.join(" ")];
            return noun;
        }
        if kind != Kind::Permanent || !leaves_out_this(filter) {
            return self.noun(filter, kind);
        }
        let mut noun = Noun::default();
        for &part in parts.iter().filter(|&&part| part != OTHER) {
            self.add(&mut noun, part, kind);
        }
        noun.adjectives.insert(0, "other".to_owned());
        noun
    }

    /// Adds the one phrase that `filters`, read as "any of", say together, and returns whether
    /// it did. Returns false for alternatives that are plain nouns.
    pub(super) fn add_special_alternatives(&mut self, noun: &mut Noun, filters: &[Filter]) -> bool {
        if let [first, second] = filters
            && let (Some((Comparison::AtMost, power)), Some((Comparison::AtMost, toughness))) =
                match first.stat_number(Stat::Power) {
                    Some(power) => (Some(power), second.stat_number(Stat::Toughness)),
                    None => (
                        second.stat_number(Stat::Power),
                        first.stat_number(Stat::Toughness),
                    ),
                }
            && power == toughness
        {
            noun.suffix(format!("with power or toughness {power} or less"));
            return true;
        }
        if filters.len() == BasicLandTypes::SUBTYPES.len()
            && BasicLandTypes::SUBTYPES
                .iter()
                .all(|&(_, subtype)| filters.contains(&Filter::Subtype(subtype)))
            && !self.words.changes_subtypes()
        {
            noun.suffix("with a basic land type".to_owned());
            return true;
        }
        // "Each other creature you control that's a token or a Rabbit".
        if let [Filter::Token, Filter::SubtypeWord(word)] = filters {
            let subtype = word.read(&self.words).name();
            noun.numbered_suffix(
                format!("that's a token or {}", with_article(subtype)),
                format!("that are tokens or {}", plural(subtype)),
            );
            return true;
        }
        if let Some(roles) = super::combat::alternatives(filters) {
            noun.adjectives.push(roles.to_owned());
            return true;
        }
        // "A green or white creature": alternative colors are one adjective, in the order the
        // card lists them (Oracle text does not always put colors in WUBRG order).
        if let Some(each) = filters
            .iter()
            .map(|f| {
                if let Filter::ColorWords(set) = f {
                    Some(colors(set.read(&self.words)))
                } else {
                    None
                }
            })
            .collect::<Option<Vec<_>>>()
            && !each.is_empty()
        {
            let names: Vec<String> = each.into_iter().flatten().collect();
            noun.adjectives.push(list(&names, "or"));
            return true;
        }
        false
    }
}

impl Noun {
    /// Several, whole alternatives joined too: "basic land cards and/or Town cards".
    pub(in crate::render) fn some_of_each(&self, kind: Kind) -> String {
        if self.alternatives.is_empty() {
            return self.phrase_joined(kind, true, "and/or");
        }
        let each: Vec<_> = (self.alternatives.iter())
            .map(|one| one.plural(kind))
            .collect();
        list(&each, "and/or")
    }
}
