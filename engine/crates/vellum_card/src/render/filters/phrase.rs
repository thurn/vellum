//! A noun phrase read out: one of the things, several of them, or one with its article.

use super::super::words::{article, list, with_article};
use super::{Kind, Noun};

/// What several permanents of several opponents are followed by.
pub(super) const OPPONENTS_CONTROL: &str = "your opponents control";

impl Noun {
    /// Its adjectives alone, when it says nothing else of what it describes: "untapped", as
    /// "as long as this artifact is untapped" says it.
    pub(in crate::render) fn adjectives_only(&self) -> Option<String> {
        (self.kinds.is_empty()
            && self.alternatives.is_empty()
            && self.suffixes.is_empty()
            && !self.token
            && !self.adjectives.is_empty())
        .then(|| self.adjectives.join(" "))
    }

    /// One of them: "nonland permanent an opponent controls".
    pub(in crate::render) fn singular(&self, kind: Kind) -> String {
        self.phrase(kind, false)
    }

    /// One of them, with its kinds joined by "and/or", as a count says them: "artifact and/or
    /// enchantment you control" in "for each artifact and/or enchantment you control". What is
    /// attached to a permanent is joined by "and": "for each Aura and Equipment attached to it".
    pub(in crate::render) fn singular_counted(&self, kind: Kind) -> String {
        let attached = (self.suffixes.iter()).any(|s| s.text(false).starts_with("attached to"));
        let text = self.phrase_joined(kind, false, if attached { "and" } else { "and/or" });
        // "For each tapped creature your opponents control", not "an opponent controls",
        // which reads as one of them.
        match self
            .suffixes
            .iter()
            .find(|s| s.text(true) == OPPONENTS_CONTROL)
        {
            Some(suffix) => text.replacen(suffix.text(false), OPPONENTS_CONTROL, 1),
            None => text,
        }
    }

    /// Several of them: "creatures you control".
    pub(in crate::render) fn plural(&self, kind: Kind) -> String {
        self.phrase(kind, true)
    }

    /// The permanent named again after it was described: "that creature" when it is of one
    /// kind, else "that permanent".
    pub(in crate::render) fn that_permanent(&self) -> String {
        match self.kinds.as_slice() {
            [one] => format!("that {one}"),
            _ => "that permanent".to_owned(),
        }
    }

    /// "That creature or planeswalker": the target again when it may be any of its kinds, as
    /// a later sentence names it ("If that creature or planeswalker would die this turn").
    pub(in crate::render) fn that_one_of(&self) -> String {
        if self.kinds.len() > 1 && self.alternatives.is_empty() {
            format!("that {}", list(&self.kinds, "or"))
        } else {
            self.that_permanent()
        }
    }

    /// One of them with its article: "a creature", "an artifact card", and "a Plains or an
    /// Island" for subtypes, which each take their own.
    pub(in crate::render) fn indefinite(&self, kind: Kind) -> String {
        let subtypes = self.kinds.len() > 1
            && self.adjectives.is_empty()
            && !self.token
            && Noun::head(kind).is_none()
            && self.kinds.iter().all(|k| k.starts_with(char::is_uppercase));
        if !self.alternatives.is_empty() {
            let each: Vec<String> = (self.alternatives.iter())
                .map(|one| one.indefinite(kind))
                .collect();
            let mut words = self.adjectives.clone();
            words.push(list(&each, "or"));
            words.extend(self.suffixes.iter().map(|s| s.text(false).to_owned()));
            return words.join(" ");
        }
        if subtypes {
            let each: Vec<String> = self.kinds.iter().map(|k| with_article(k)).collect();
            let mut words = vec![list(&each, "or")];
            words.extend(self.suffixes.iter().map(|s| s.text(false).to_owned()));
            return words.join(" ");
        }
        let phrase = self.singular(kind);
        if phrase.starts_with("other ") {
            return format!("an{phrase}");
        }
        format!("{} {phrase}", article(&phrase))
    }
}
