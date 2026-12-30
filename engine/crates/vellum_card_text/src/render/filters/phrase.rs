//! A noun phrase read out: one of the things, several of them, or one with its article.

use super::super::words::{article, list, plural, with_article};
use super::{Kind, Noun};
use crate::effect::Objects;
use crate::filter::Filter;
use crate::ids::Zone;

/// What several permanents of several opponents are followed by.
pub(super) const OPPONENTS_CONTROL: &str = "your opponents control";

/// Whether `suffix` says whose graveyard a card is in: "in your graveyard".
fn names_a_graveyard(suffix: &str) -> bool {
    suffix.starts_with("in ") && suffix.ends_with(" graveyard")
}

impl Noun {
    /// Leaves out the adjective `word`, which the rest of the sentence already says.
    pub(in crate::render) fn leave_unsaid(&mut self, word: &str) {
        self.adjectives.retain(|adjective| adjective != word);
    }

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

    /// Drops "nontoken" and says whether it was there: a filter of cards leaves out tokens, and
    /// text about cards doesn't say so.
    pub(in crate::render) fn take_nontoken(&mut self) -> bool {
        let before = self.adjectives.len();
        self.adjectives.retain(|adjective| adjective != "nontoken");
        self.adjectives.len() < before
    }

    /// Says the graveyard once, after all its alternatives, when each of them names the same
    /// one: "artifact card, enchantment card, or legendary card from your graveyard".
    pub(super) fn shared_graveyard(&mut self) {
        let graveyard = |noun: &Noun| {
            let last = noun.suffixes.last()?.text(false);
            names_a_graveyard(last).then(|| last.to_owned())
        };
        let Some(shared) = self.alternatives.first().and_then(graveyard) else {
            return;
        };
        if (self.alternatives.iter()).all(|one| graveyard(one).as_ref() == Some(&shared)) {
            for one in &mut self.alternatives {
                one.suffixes.pop();
            }
            self.suffixes.push(super::Suffix::Fixed(shared));
        }
    }

    /// Moves the graveyard after what else is said of a target card: "creature card with mana
    /// value 3 or less from your graveyard".
    pub(super) fn graveyard_last(&mut self) {
        let at = (self.suffixes.iter()).position(|suffix| names_a_graveyard(suffix.text(false)));
        if let Some(at) = at {
            let graveyard = self.suffixes.remove(at);
            self.suffixes.push(graveyard);
        }
    }

    /// Adds `text`, the zone a card comes from, after what else is said of it but before what it
    /// shares with other objects: "creature card with mana value 3 or less from your hand", but
    /// "creature card from your hand that shares a creature type with each creature tapped this way".
    pub(in crate::render) fn say_zone(&mut self, text: String) {
        let at = (self.suffixes.iter())
            .position(|suffix| suffix.text(false).starts_with("that shares "))
            .unwrap_or(self.suffixes.len());
        self.suffixes.insert(at, super::Suffix::Fixed(text));
    }

    /// Adds `text` before the words that say whose graveyard it is in: "creature card of an
    /// opponent's choice from your graveyard".
    pub(super) fn before_graveyard(&mut self, text: String) {
        let at = self.suffixes.len() - usize::from(self.names_graveyard());
        self.suffixes.insert(at, super::Suffix::Fixed(text));
    }

    /// Whether it ends by saying whose graveyard it is in.
    pub(super) fn names_graveyard(&self) -> bool {
        (self.suffixes.last()).is_some_and(|suffix| names_a_graveyard(suffix.text(false)))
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

    /// Whether the words after the noun ask a mana value.
    pub(in crate::render) fn asks_mana_value(&self) -> bool {
        (self.suffixes.iter()).any(|s| s.text(false).starts_with("with mana value"))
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

    /// Adds card types: two of them read in the order a type line does, "artifact creature"
    /// and "land creature", whichever the filter names first
    /// ([CR 205.1](https://yawgatog.com/resources/magic-rules/#R2051)).
    pub(super) fn card_types(&mut self, names: Vec<String>) {
        let rank = |word: &str| {
            ["enchantment", "artifact", "land", "creature"]
                .iter()
                .position(|&each| each == word)
        };
        if let ([old], [new]) = (self.kinds.as_slice(), names.as_slice())
            && let (Some(old_rank), Some(new_rank)) = (rank(old), rank(new))
            && old_rank < new_rank
        {
            self.adjectives.push(old.clone());
            self.kinds = names;
        } else {
            self.kind_or_adjective(names);
        }
    }

    /// Adds supertypes, which come before any subtype: "legendary Spirit permanent card".
    pub(super) fn supertypes(&mut self, names: Vec<String>) {
        let at = (self.adjectives.iter())
            .position(|word| word.starts_with(char::is_uppercase))
            .unwrap_or(self.adjectives.len());
        self.adjectives.splice(at..at, names);
    }

    /// Adds "of the chosen color", which comes before who controls it: "creatures of the
    /// chosen type your opponents control".
    pub(super) fn chosen(&mut self, text: String) {
        match (self.suffixes.iter()).position(|s| s.text(true) == OPPONENTS_CONTROL) {
            Some(at) if text.starts_with("of ") => {
                self.suffixes.insert(at, super::Suffix::Fixed(text));
            }
            _ => self.suffix(text),
        }
    }

    /// Whether a phrase after it speaks of "it" or qualifies the noun with "that's ...", so that
    /// each one is said on its own: "each other creature you control with a +1/+1 counter on it",
    /// "each other creature you control that's a Wolf or a Werewolf".
    pub(in crate::render) fn speaks_of_it(&self) -> bool {
        (self.suffixes.iter())
            .any(|s| s.text(false).ends_with(" on it") || s.text(false).starts_with("that's "))
    }

    /// Each of them in the singular, after "each": "creature and planeswalker", and
    /// "creature your opponents control", since "an opponent controls" reads as one of them.
    pub(in crate::render) fn each_one(&self, kind: Kind) -> String {
        let text = self.every(kind, false);
        match (self.suffixes.iter()).find(|s| s.text(true) == OPPONENTS_CONTROL) {
            Some(suffix) => text.replacen(suffix.text(false), OPPONENTS_CONTROL, 1),
            None => text,
        }
    }

    /// The noun the kind of thing gives when the filter names none, or after the types it
    /// names ("artifact card").
    pub(super) fn head(kind: Kind) -> Option<&'static str> {
        match kind {
            Kind::Permanent => None,
            Kind::Card(_) => Some("card"),
            Kind::Spell => Some("spell"),
            Kind::Player => Some("player"),
            Kind::Source => Some("source"),
            Kind::Ability(abilities) => Some(abilities.noun()),
        }
    }

    /// The phrase, one thing or several.
    pub(super) fn phrase(&self, kind: Kind, several: bool) -> String {
        self.phrase_joined(kind, several, "or")
    }

    /// The phrase for every object it describes, whose kinds Oracle text joins with "and":
    /// "all artifacts and enchantments", "each artifact, creature, and enchantment".
    pub(in crate::render) fn every(&self, kind: Kind, several: bool) -> String {
        self.phrase_joined(kind, several, "and")
    }

    /// The phrase, one thing or several, with its kinds joined by `joiner`.
    pub(in crate::render) fn phrase_joined(
        &self,
        kind: Kind,
        several: bool,
        joiner: &str,
    ) -> String {
        let form = |noun: &String| if several { plural(noun) } else { noun.clone() };
        let kinds: Vec<String> = self.kinds.iter().map(form).collect();
        let head = if self.token && kind == Kind::Permanent {
            Some("token")
        } else if self.card {
            Some("card")
        } else {
            Noun::head(kind)
        };
        let named = match (kinds.as_slice(), head) {
            _ if !self.alternatives.is_empty() => {
                // "Spider spells and noncreature spells"; a count's "and/or" joins only types.
                let joiner = if joiner == "and" { "and" } else { "or" };
                self.alternatives_phrase(kind, |one| one.phrase(kind, several), joiner)
            }
            ([], None) => form(&"permanent".to_owned()),
            ([], Some(head)) => form(&head.to_owned()),
            (_, None) => list(&kinds, joiner),
            (_, Some(_)) if kind == Kind::Player => list(&kinds, joiner),
            (_, Some(head)) => format!("{} {}", list(&self.kinds, joiner), form(&head.to_owned())),
        };
        // "Noncreature, nonland card": negated types are listed with commas.
        let mut words: Vec<String> = Vec::new();
        for adjective in &self.adjectives {
            match words.last_mut() {
                Some(last) if last.starts_with("non") && adjective.starts_with("non") => {
                    last.push_str(", ");
                    last.push_str(adjective);
                }
                _ => words.push(adjective.clone()),
            }
        }
        if self.token && kind != Kind::Permanent {
            words.push("token".to_owned());
        }
        // "Commanders you control", for what the definition calls only a commander.
        if self.kinds.is_empty()
            && self.alternatives.is_empty()
            && head.is_none()
            && words.last().is_some_and(|word| word == "commander")
        {
            words.pop();
            words.push(form(&"commander".to_owned()));
        } else {
            words.push(named);
        }
        words.extend(self.suffixes.iter().map(|s| s.text(several).to_owned()));
        words.join(" ")
    }

    /// One of them with its article: "a creature", "an artifact card", and "a Plains or an
    /// Island" for subtypes, which each take their own.
    pub(in crate::render) fn indefinite(&self, kind: Kind) -> String {
        let subtypes = !self.one_article
            && self.kinds.len() > 1
            && self.adjectives.is_empty()
            && !self.token
            && Noun::head(kind).is_none()
            && self.kinds.iter().all(|k| k.starts_with(char::is_uppercase));
        if !self.alternatives.is_empty() {
            let mut words = self.adjectives.clone();
            words.push(self.indefinite_alternatives(kind));
            words.extend(self.suffixes.iter().map(|s| s.text(false).to_owned()));
            return words.join(" ");
        }
        if subtypes {
            // One article for the list, as "a Goblin or Orc".
            let mut words = vec![with_article(&list(&self.kinds, "or"))];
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

impl crate::render::Ctx {
    /// Handles `Filter::All` when it pairs `Filter::Types(Types::CREATURE)` with a union of two
    /// or more subtypes (`Filter::AnyOf(&[SubtypeWord(_), ...])`), rendering "creature ...
    /// that's a Wolf or a Werewolf" instead of "creature Wolves and Werewolves".
    pub(super) fn add_all_with_subtype_union(
        &mut self,
        noun: &mut Noun,
        filters: &[Filter],
        kind: Kind,
    ) -> bool {
        if kind != Kind::Permanent || !filters.contains(&Filter::Types(crate::Types::CREATURE)) {
            return false;
        }
        // Where the card says "each", a union with a card type among its subtypes is said the
        // same way: "that's an artifact or Human".
        let says_each = self.says_each();
        let listed = |part: &Filter| match part {
            Filter::SubtypeWord(_) => true,
            Filter::Types(_) => says_each,
            _ => false,
        };
        let Some((index, subtypes)) = filters.iter().enumerate().find_map(|(i, f)| match f {
            Filter::AnyOf(parts)
                if parts.len() >= 2
                    && !super::alternatives::is_outlaw(parts)
                    && parts.iter().all(listed) =>
            {
                Some((i, *parts))
            }
            _ => None,
        }) else {
            return false;
        };
        for (i, &each) in filters.iter().enumerate() {
            if i != index {
                self.add(noun, each, kind);
            }
        }
        let names: Vec<String> = subtypes
            .iter()
            .filter_map(|&p| match p {
                Filter::SubtypeWord(word) => Some(word.read(&self.words).name().to_owned()),
                Filter::Types(_) => Some(self.noun(p, kind).singular(kind)),
                _ => None,
            })
            .collect();
        let singular: Vec<String> = names.iter().map(|n| with_article(n)).collect();
        let plural_names: Vec<String> = names.iter().map(|n| plural(n)).collect();
        // A list with a card type has one article: "an artifact or Human".
        let one = if subtypes.iter().any(|p| matches!(p, Filter::Types(_))) {
            with_article(&list(&names, "or"))
        } else {
            list(&singular, "or")
        };
        noun.numbered_suffix(
            format!("that's {one}"),
            format!("that are {}", list(&plural_names, "or")),
        );
        true
    }
    /// "Other black creatures get", as the subject of a static ability and of what an enters,
    /// "whenever you attack" or activated ability does. A trigger on anything else keeps "each
    /// other attacking creature gets", as does a noun with a phrase that speaks of "it".
    pub(in crate::render) fn others_together(&mut self, objects: Objects) -> Option<String> {
        if let Objects::Other(&Objects::All {
            zone: Zone::Battlefield,
            filter,
        }) = objects
            && filter.reads_amount().is_none()
            && (self.says_others_together()
                || (self.trigger).is_none_or(|t| {
                    matches!(
                        t.event,
                        crate::TriggerEvent::Enters
                            | crate::TriggerEvent::PlayerAttacks(_)
                            | crate::TriggerEvent::Step(crate::TurnStep::BeginningOfCombat)
                    )
                }))
        {
            let noun = self.noun(filter, Kind::Permanent);
            if !noun.speaks_of_it() {
                return Some(format!("other {}", noun.every(Kind::Permanent, true)));
            }
        }
        None
    }
}
