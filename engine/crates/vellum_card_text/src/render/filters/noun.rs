//! Noun phrase builders (`Kind`, `Suffix`, `Noun`) for [`super`].

use crate::effect::Objects;
use crate::ids::Zone;
use crate::target::Abilities;

use super::super::words::{list, with_article};

/// The kind of thing a filter is read over, which names it when the filter names no type:
/// "permanent", "card", "spell", "player".
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::render) enum Kind {
    Permanent,
    /// A card in a zone other than the battlefield and the stack, the zone named when known
    /// ("in your graveyard").
    Card(Option<Zone>),
    Spell,
    Player,
    /// A source of damage, whatever zone it is in: "a red source of your choice".
    Source,
    /// An ability on the stack: "activated or triggered ability".
    Ability(Abilities),
}

impl Kind {
    /// The kind of object an instruction over a zone means: permanents on the battlefield,
    /// spells on the stack and cards elsewhere
    /// ([CR 609.2](https://yawgatog.com/resources/magic-rules/#R6092)).
    pub(in crate::render) fn of_zone(zone: Zone) -> Kind {
        match zone {
            Zone::Battlefield | Zone::Nowhere | Zone::Merged | Zone::Outside => Kind::Permanent,
            Zone::Stack => Kind::Spell,
            Zone::Library
            | Zone::Hand
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Command
            | Zone::Ante => Kind::Card(Some(zone)),
        }
    }

    /// What the members of a set that pass a filter are called ([`Objects::Matching`]):
    /// permanents of a set on the battlefield, and cards of any other.
    pub(in crate::render) const fn of_matching(objects: Objects) -> Kind {
        let on_battlefield = matches!(
            objects,
            Objects::All {
                zone: Zone::Battlefield,
                ..
            } | Objects::InZoneOf {
                zone: Zone::Battlefield,
                ..
            }
        );
        if on_battlefield {
            Kind::Permanent
        } else {
            Kind::Card(None)
        }
    }
}

/// A phrase after a noun, either fixed ("you control") or agreeing with its number
/// ("with a +1/+1 counter on it" / "with +1/+1 counters on them").
#[derive(Clone)]
pub(super) enum Suffix {
    Fixed(String),
    Numbered { singular: String, plural: String },
}

impl Suffix {
    pub(super) fn text(&self, several: bool) -> &str {
        match self {
            Suffix::Fixed(text) => text,
            Suffix::Numbered { singular, plural } => {
                if several {
                    plural
                } else {
                    singular
                }
            }
        }
    }
}

/// The words for [`crate::filter::Filter::AttackingYouOrYourPlaneswalkers`] after its noun.
pub(in crate::render) const ATTACKING_YOU: &str = "attacking you and/or planeswalkers you control";

/// A noun phrase built from a filter: words before the noun, the noun or its alternatives,
/// and words after it.
#[derive(Clone, Default)]
pub(in crate::render) struct Noun {
    pub(super) adjectives: Vec<String>,
    pub(super) token: bool,
    /// Its head is "card" though it is a spell: "casts an instant or sorcery card".
    pub(super) card: bool,
    /// The card types or subtypes it may be, any one of them: "creature", "enchantment",
    /// "planeswalker". Each subtype among them takes its own article ("a Plains or an
    /// Island").
    pub(super) kinds: Vec<String>,
    /// Its kinds are subtypes that one article covers: "a Samurai or Warrior you control".
    pub(super) one_article: bool,
    /// Things it may be, each a noun phrase of its own that ends in the head noun ("non-Avatar
    /// creature card", "planeswalker card"), in place of `kinds` where an alternative says
    /// more than a type. Each takes its own article: "a non-Avatar creature card or a
    /// planeswalker card".
    pub(super) alternatives: Vec<Noun>,
    /// Words after the noun: "you control", "in your graveyard", "with mana value 2 or
    /// less".
    pub(super) suffixes: Vec<Suffix>,
}

impl Noun {
    /// One of what it names, after one article, or after one each where it may be one of several
    /// things: "a Doctor card, a card with doctor's companion, or a Vehicle card".
    pub(in crate::render) fn one_of(&self, kind: Kind) -> String {
        if self.alternatives.is_empty() {
            with_article(&self.singular(kind))
        } else {
            self.indefinite(kind)
        }
    }

    /// Says `adjective` before any other: "white" in "a white Dragon".
    pub(in crate::render) fn first_adjective(&mut self, adjective: &str) {
        self.adjectives.insert(0, adjective.to_owned());
    }

    /// Says that it is `state` ("untapped") and that you control it, where the filter did not.
    pub(in crate::render) fn of_yours(&mut self, state: &str) {
        if !self.adjectives.iter().any(|adjective| adjective == state) {
            self.adjectives.insert(0, state.to_owned());
        }
        let theirs = ["you control", "an opponent controls"];
        if !(self.suffixes.iter()).any(|s| theirs.contains(&s.text(false))) {
            self.before_with("you control".to_owned());
        }
    }

    /// Places a suffix before "an opponent controls", "your opponents control" or "defending
    /// player controls", which Oracle text says last: "creature with flying an opponent
    /// controls". After "you control" it stays where it is.
    pub(in crate::render) fn before_opponents(&mut self, text: String) {
        let at = self.suffixes.iter().position(|suffix| {
            let said = suffix.text(false);
            said.contains("opponent") && said.contains("control")
                || said == "defending player controls"
        });
        match at {
            Some(at) => self.suffixes.insert(at, Suffix::Fixed(text)),
            None => self.suffix(text),
        }
    }

    /// Places a suffix before any `"with ..."` clause, so `"on the battlefield"` sits
    /// between `"creature"` (or `"creature you control"`) and `"with mana value ..."`.
    pub(in crate::render) fn before_with(&mut self, text: String) {
        let at = self
            .suffixes
            .iter()
            .position(|s| s.text(false).starts_with("with "))
            .unwrap_or(self.suffixes.len());
        self.suffixes.insert(at, Suffix::Fixed(text));
    }

    /// Adds words directly after the head noun, before any filter qualifications.
    pub(in crate::render) fn prepend_suffix(&mut self, text: String) {
        self.suffixes.insert(0, Suffix::Fixed(text));
    }

    /// Whether `text` is one of the words after the noun.
    pub(in crate::render) fn has_suffix(&self, text: &str) -> bool {
        self.suffixes.iter().any(|s| s.text(false) == text)
    }

    /// Takes `text` back out of the words after the noun, where something else says it.
    pub(in crate::render) fn drop_suffix(&mut self, text: &str) {
        self.suffixes.retain(|s| s.text(false) != text);
    }

    pub(in crate::render) fn suffix(&mut self, text: String) {
        self.suffixes.push(Suffix::Fixed(text));
    }

    /// Appends a suffix whose wording agrees with whether the noun is singular or plural.
    pub(super) fn numbered_suffix(&mut self, singular: String, plural: String) {
        self.suffixes.push(Suffix::Numbered { singular, plural });
    }

    /// Sets the kinds, or when they are set, says these as words before them ("artifact
    /// creature").
    pub(in crate::render) fn kind_or_adjective(&mut self, names: Vec<String>) {
        if self.kinds.is_empty() && self.alternatives.is_empty() {
            self.kinds = names;
        } else {
            self.adjectives.push(list(&names, "or"));
        }
    }
}
