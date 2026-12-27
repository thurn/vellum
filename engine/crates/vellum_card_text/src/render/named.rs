//! The words a card records for the objects its text names again ([`crate::Wording::refers`]):
//! "it", "that creature", "the token" or the card's name.
//!
//! While such an ability is written, [`Ctx::naming`] puts marks around each word for an object,
//! which hold the object the definition names there. [`Ctx::reworded`] takes the marks out of
//! the finished text and writes the recorded words in their places. It leaves out a word that
//! would read as another object, so the text of a card whose definition names the wrong object
//! still differs from its Oracle text.

use super::{Attached, Ctx};
use crate::effect::Objects;
use crate::filter::Filter;
use crate::target::{TargetKind, TargetSpec};
use crate::trigger::{Subject, Trigger, TriggerEvent};
use crate::{DealtTo, Reference, ReferenceNoun, SpecIx, Subtype, Types};

/// The marks: this one, the object as a character counted from [`FIRST`], the words, [`CLOSE`].
/// All are private-use characters, which no card's text has.
const OPEN: char = '\u{E000}';
const CLOSE: char = '\u{E001}';
const FIRST: u32 = 0xE100;

/// How a card's text refers to itself besides its name: "this creature" (CR 201.5).
const SELF_WORDS: [&str; 17] = [
    "artifact",
    "battle",
    "creature",
    "enchantment",
    "land",
    "permanent",
    "planeswalker",
    "spell",
    "card",
    "equipment",
    "fortification",
    "aura",
    "vehicle",
    "spacecraft",
    "saga",
    "siege",
    "room",
];

/// The words that begin a phrase for objects that the text has not named before.
const INTRODUCES: [&str; 13] = [
    "a", "an", "any", "another", "target", "each", "one", "top", "two", "three", "four", "five",
    "x",
];

/// The most words between one of [`INTRODUCES`] and its noun: "another target attacking
/// legendary artifact creature".
const BETWEEN: usize = 5;

/// `text` without marks.
pub(super) fn unmarked(text: &str) -> String {
    text.chars().filter(|&c| !is_mark(c)).collect()
}

/// Whether `c` belongs to a mark, not to the text.
pub(super) fn is_mark(c: char) -> bool {
    ('\u{E000}'..='\u{F8FF}').contains(&c)
}

/// The possessive of a marked "it", which keeps its marks, or `None` for other words.
pub(super) fn marked_its(who: &str) -> Option<String> {
    (who.starts_with(OPEN) && unmarked(who) == "it").then(|| who.replacen("it", "its", 1))
}

/// What follows `subject` and a space at the start of `text`, whose marks may be around it.
pub(super) fn after_subject<'a>(text: &'a str, subject: &str) -> Option<&'a str> {
    text.trim_start_matches(is_mark)
        .strip_prefix(subject)?
        .trim_start_matches(is_mark)
        .strip_prefix(' ')
}

/// Words of the text that mean an object, between the bytes `start` and `end`.
#[derive(Clone, Copy, Debug)]
struct Words {
    start: usize,
    end: usize,
    kind: Kind,
    /// Whether they mean several objects.
    several: bool,
    /// Whether they are a name that a card is searched for by, as after "a card named".
    quoted: bool,
}

/// An object that a mark names, as the ability that names it reads it: a delayed or reflexive
/// ability written inside another has targets and a trigger of its own.
#[derive(Clone, Copy)]
pub(super) struct NamedObject {
    object: Objects,
    targets: &'static [TargetSpec],
    trigger: Option<&'static Trigger>,
}

impl NamedObject {
    /// Whether this is the object the text named `earlier`.
    fn is_same(self, earlier: Earlier) -> bool {
        let on_trigger =
            |object| matches!(object, Objects::TriggeredOn | Objects::TriggeredOnIn(_));
        // What names an object by the text around it, not by what an instruction did.
        let stands_alone = is_this(self.object)
            || on_trigger(self.object)
            || matches!(self.object, Objects::Target(_) | Objects::AttachedTo);
        match earlier {
            Earlier::Is(earlier) if is_this(self.object) => is_this(earlier.object),
            Earlier::Is(earlier) if stands_alone => {
                self == earlier || on_trigger(self.object) && on_trigger(earlier.object)
            }
            // What an instruction acted on is an object that instruction named.
            Earlier::Is(earlier) => !is_this(earlier.object),
            Earlier::Attached => {
                self.object == Objects::AttachedTo
                    || self.object == Objects::TriggeredOn
                        && (self.trigger)
                            .is_some_and(|trigger| matches!(trigger.subject, Subject::AttachedTo))
            }
            Earlier::OfTrigger => {
                !is_this(self.object)
                    && !matches!(self.object, Objects::Target(_) | Objects::AttachedTo)
            }
            Earlier::Unknown => !stands_alone,
        }
    }
}

impl PartialEq for NamedObject {
    fn eq(&self, other: &NamedObject) -> bool {
        self.object == other.object
            && (!matches!(self.object, Objects::Target(_))
                || std::ptr::eq(self.targets, other.targets))
    }
}

/// The words of a finished text that mean objects, and what its marks said of them.
struct Named {
    all: Vec<Words>,
    /// The bytes each mark was around, with its object.
    spans: Vec<(usize, usize, NamedObject)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The card's name or "this creature".
    Name,
    /// "It", "its", "them" or "they".
    Pronoun,
    /// "That creature", "those cards", "the token": the noun.
    Noun(ReferenceNoun),
    /// "Enchanted creature" or "equipped creature".
    Attached,
    /// "Target creature", "a token": an object the text names for the first time.
    New,
}

/// Where `words` are the host in "attach ... to [words]", `words` moved back to the verb.
fn attaching(text: &str, words: Words) -> Option<Words> {
    let said = text[..words.start].strip_suffix(" to ")?;
    let sentence = said.rfind('.').map_or(0, |end| end + 1);
    let start = sentence + said[sentence..].find("attach ")?;
    Some(Words { start, ..words })
}

/// An object the text named before the word being written.
#[derive(Clone, Copy)]
enum Earlier {
    Is(NamedObject),
    /// What "enchanted creature" and "equipped creature" name.
    Attached,
    /// "Whenever a creature attacks": the object of the trigger event.
    OfTrigger,
    Unknown,
}

impl Ctx {
    /// `said`, the words for `objects`, marked with them if the ability being written records
    /// words for its objects.
    pub(super) fn naming(&self, objects: Objects, said: String) -> String {
        let records = (self.wording).is_some_and(|wording| !wording.references().is_empty());
        if !records || said.starts_with(OPEN) {
            return said;
        }
        let Some(object) = u32::try_from(self.named_objects.borrow().len())
            .ok()
            .and_then(|n| char::from_u32(FIRST + n))
            .filter(|&c| is_mark(c))
        else {
            return said;
        };
        let named = self.meant(objects);
        self.named_objects.borrow_mut().push(named);
        format!("{OPEN}{object}{said}{CLOSE}")
    }

    /// [`Ctx::carried_subject`], marked as the object the delayed ability carries, so that a
    /// later "its" can be said of "that creature".
    pub(super) fn marked_carried_subject(&mut self, filter: crate::Filter) -> String {
        let said = self.carried_subject(filter);
        self.naming(Objects::Carried, said)
    }

    /// `text`, a whole paragraph, without its marks and with the recorded words for objects.
    pub(super) fn reworded(&self, text: String) -> String {
        let named = self.named_objects.take();
        let references = self.wording.map_or(&[][..], |wording| wording.references());
        if references.is_empty() {
            return text;
        }
        let (mut text, spans) = parted(&text, &named);
        let named = Named {
            all: self.object_words(&text),
            spans,
        };
        let said: Vec<Words> = (named.all.iter().copied())
            .filter(|words| words.kind != Kind::New)
            .collect();
        let mut changes: Vec<(Words, Reference)> = references
            .iter()
            .filter_map(|&(n, word)| {
                let words = *said.get(usize::from(n))?;
                self.can_be_called(&text, &named, words, word)
                    .then_some((words, word))
            })
            .collect();
        changes.sort_by_key(|(words, _)| std::cmp::Reverse(words.start));
        for (words, word) in changes {
            self.replace(&mut text, words, word);
        }
        text
    }

    /// Writes `word` in place of `words`, in the same number, case and possessive.
    fn replace(&self, text: &mut String, words: Words, word: Reference) {
        let old = &text[words.start..words.end];
        let mut end = words.end;
        let possessive = old.eq_ignore_ascii_case("its")
            || words.kind != Kind::Pronoun && text[end..].starts_with("'s ");
        let capital = old.starts_with(char::is_uppercase)
            && (words.kind != Kind::Name || old.starts_with("This"));
        // "It's" is "that creature is" with a noun.
        let is = old.eq_ignore_ascii_case("it") && text[end..].starts_with("'s ");
        if is || possessive && words.kind != Kind::Pronoun {
            end += "'s".len();
        }
        let new = match (word, words.several) {
            (Reference::Name, _) => self.this.clone(),
            (Reference::It, false) => "it".to_owned(),
            (Reference::It, true) if words.kind == Kind::Pronoun => old.to_owned(),
            (Reference::It, true) => "them".to_owned(),
            (Reference::That(noun), false) => format!("that {}", noun.name()),
            (Reference::That(noun), true) => format!("those {}s", noun.name()),
            (Reference::The(noun), false) => format!("the {}", noun.name()),
            (Reference::The(noun), true) => format!("the {}s", noun.name()),
        };
        let mut new = if possessive {
            super::words::possessive(&new)
        } else if is {
            super::words::be(&new, false, true)
        } else {
            // "That creature is" is "it's".
            let contracted =
                word == Reference::It && !words.several && text[end..].starts_with(" is ");
            if contracted {
                end += " is".len();
                "it's".to_owned()
            } else {
                new
            }
        };
        if capital {
            new = super::words::capitalized(&new);
        }
        text.replace_range(words.start..end, &new);
    }

    /// Whether `word` in place of `words` would still be read as the same object. The object is
    /// the one the last words before that could mean it name, and the card's name is only ever
    /// this object.
    fn can_be_called(&self, text: &str, named: &Named, words: Words, word: Reference) -> bool {
        let marked = (named.spans.iter())
            .filter(|span| span.0 == words.start)
            .min_by_key(|span| span.1);
        let object = match (words.kind, marked) {
            (Kind::Name, _) => self.meant(Objects::This),
            (_, Some(&(.., object))) => object,
            (_, None) => return self.reads_the_same(text, named, words, word),
        };
        // "Whenever this creature becomes blocked by a creature, it deals 2 damage ...":
        // this object, already named, is "it", though another object was named since.
        if words.kind == Kind::Name
            && word == Reference::It
            && is_this(object.object)
            && (named.all.iter())
                .any(|earlier| earlier.kind == Kind::Name && earlier.end <= words.start)
        {
            return true;
        }
        // "As long as equipped creature is a Human, it has lifelink": the condition has named
        // the host, and what it says the host is names nothing new.
        if words.kind == Kind::Attached
            && word == Reference::It
            && named
                .before(words)
                .any(|earlier| earlier.kind == Kind::Attached)
            && text.starts_with("As long as ")
        {
            return true;
        }
        let noun = match word {
            Reference::Name => return is_this(object.object),
            Reference::It => None,
            Reference::That(noun) | Reference::The(noun) => {
                if is_this(object.object) || !self.can_be(object, noun) {
                    return false;
                }
                Some(noun)
            }
        };
        // Nothing is attached to itself (see CR 301.5c and CR 303.4d), so in "attach up to one
        // target Equipment to it" the word reads past what is attached.
        let words = match word {
            Reference::It => attaching(text, words).unwrap_or(words),
            _ => words,
        };
        // "That creature" is the last creature named, where the text has named one.
        noun.and_then(|noun| named.last_called(text, words, noun))
            .or_else(|| match noun {
                Some(ReferenceNoun::Card) => named.last_that_may_be_a_card(text, words),
                _ => named.last_before(words),
            })
            // Where nothing is named before, the trigger event's object is all it can be.
            .map_or(object.object == Objects::TriggeredOn, |last| {
                object.is_same(self.earlier(text, named, last))
            })
    }

    /// Whether `word` reads as the same object as `words` do, where no mark says which object
    /// that is: the template that wrote them means the object named last before, and `word`
    /// names that one too. "Search your library for a card, reveal it" is "... reveal that
    /// card", and "exile the top card of your library. You may play that card" is "... it".
    fn reads_the_same(&self, text: &str, named: &Named, words: Words, word: Reference) -> bool {
        // In "attach this Aura to it", the word reads past what is attached.
        let words = match word {
            Reference::It => attaching(text, words).unwrap_or(words),
            _ => attaching(text, words)
                .filter(|_| words.kind == Kind::Pronoun)
                .unwrap_or(words),
        };
        let Some(last) = named.last_before(words) else {
            return false;
        };
        let is_last = |noun| {
            named.last_called(text, words, noun).is_some_and(|called| {
                called.end == last.end
                    || matches!(
                        (
                            self.earlier(text, named, called),
                            self.earlier(text, named, last)
                        ),
                        (Earlier::Is(called), Earlier::Is(last)) if called == last
                    )
            })
        };
        match (words.kind, word) {
            (Kind::Pronoun, Reference::That(noun) | Reference::The(noun))
            | (Kind::Noun(noun), Reference::It) => is_last(noun),
            (Kind::Noun(noun), Reference::That(other) | Reference::The(other)) => noun == other,
            (Kind::Pronoun, Reference::It) => true,
            (Kind::Pronoun, Reference::Name) => last.kind == Kind::Name,
            (Kind::Attached, Reference::It) => last.kind == Kind::Attached,
            _ => false,
        }
    }

    /// The object that `words`, somewhere in `text`, name.
    fn earlier(&self, text: &str, named: &Named, words: Words) -> Earlier {
        let marked = (named.spans.iter())
            .filter(|span| span.0 <= words.start && words.end <= span.1)
            .min_by_key(|span| span.1 - span.0);
        match (words.kind, marked) {
            (Kind::Name, _) => return Earlier::Is(self.meant(Objects::This)),
            (Kind::Attached, _) => return Earlier::Attached,
            (_, Some(&(.., object))) => return Earlier::Is(object),
            (_, None) => {}
        }
        // A template that writes "target creature" itself leaves it without a mark.
        let said = &text[words.start..words.end];
        if self.targets.len() == 1 && said.to_lowercase().starts_with("target ") {
            return Earlier::Is(self.meant(Objects::Target(SpecIx::new(0))));
        }
        // "Until end of turn, whenever a creature deals damage to you, destroy it."
        let after = if text.starts_with("Until ") {
            text.find(", ").map_or(0, |comma| comma + 2)
        } else {
            0
        };
        let lead = self
            .trigger
            .map_or(0, |_| text[after..].find(", ").map_or(0, |end| after + end));
        if words.end <= lead {
            return Earlier::OfTrigger;
        }
        Earlier::Unknown
    }

    /// What `object` stands for in the ability being written: what a delayed ability carries,
    /// for [`Objects::Carried`], and this object where the trigger is its own entering or
    /// leaving.
    fn meant(&self, object: Objects) -> NamedObject {
        let mut trigger = self.trigger;
        let mut targets = self.targets;
        let mut object = object;
        // The creature of "when that creature dies this turn" is the one the delayed ability
        // carries.
        if matches!(object, Objects::TriggeredOn)
            && trigger.is_some_and(|trigger| matches!(trigger.subject, Subject::Carried(_)))
        {
            object = Objects::Carried;
        }
        if object == Objects::Carried
            && let Some(carried) = self.carried_object()
        {
            object = carried;
            // The ability that made the delayed one is the one whose wording this is, and
            // its targets are the ones a carried target names.
            if let Some((wording, face)) = self.wording.zip(self.face) {
                let maker = face.ability(wording.ability);
                trigger = maker.trigger();
                targets = maker.targets();
            }
        }
        let own = trigger.is_some_and(|trigger| {
            matches!(trigger.subject, Subject::This)
                && matches!(
                    trigger.event,
                    TriggerEvent::Enters
                        | TriggerEvent::Dies
                        | TriggerEvent::Leaves
                        | TriggerEvent::PutIntoGraveyard { .. }
                )
        });
        if own && matches!(object, Objects::TriggeredOn | Objects::TriggeredOnIn(_)) {
            object = Objects::This;
        }
        NamedObject {
            object,
            targets,
            trigger,
        }
    }

    /// Whether `object` can be what `noun` says, as far as the definition says what it is.
    fn can_be(&self, named: NamedObject, noun: ReferenceNoun) -> bool {
        // An object is a card wherever it goes next: "exile target creature, then return that
        // card".
        if noun == ReferenceNoun::Card {
            return true;
        }
        let (filter, spell) = match named.object {
            Objects::Target(n) => {
                let Some(spec) = named.targets.get(n.index()) else {
                    return false;
                };
                let kind = spec.kind;
                if matches!(kind, TargetKind::SpellOrPermanent) {
                    return true;
                }
                if matches!(kind, TargetKind::Player) {
                    return false;
                }
                (spec.filter, kind == TargetKind::Spell)
            }
            Objects::TriggeredOn | Objects::TriggeredOnIn(_) => {
                let Some(trigger) = named.trigger else {
                    return true;
                };
                // Where damage is dealt to a permanent, the event is about that permanent,
                // not the source the subject names.
                let damaged = match trigger.event {
                    TriggerEvent::DealsDamage {
                        to: DealtTo::Permanent(filter) | DealtTo::SoleTarget(filter),
                        ..
                    } => Some(Subject::A(*filter)),
                    _ => None,
                };
                let filter = match damaged.unwrap_or(trigger.subject) {
                    Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter) => {
                        filter
                    }
                    Subject::AttachedTo => return self.attached_is(noun),
                    _ => Filter::Any,
                };
                if matches!(
                    trigger.event,
                    TriggerEvent::BecomesTargetOfSpell | TriggerEvent::BecomesTargetOfSpellOf(_)
                ) {
                    return noun == ReferenceNoun::Spell;
                }
                (filter, trigger.event.is_cast())
            }
            Objects::AttachedTo => return self.attached_is(noun),
            _ => return true,
        };
        match noun {
            ReferenceNoun::Spell => spell,
            _ if spell => false,
            ReferenceNoun::Card | ReferenceNoun::Permanent => true,
            ReferenceNoun::Token => filter.requires(Filter::Token),
            _ => admits(filter, noun, &self.words).unwrap_or(true),
        }
    }

    /// Whether what this Aura or Equipment is attached to is `noun`.
    fn attached_is(&self, noun: ReferenceNoun) -> bool {
        match self.attached {
            Attached::Aura { noun: said, .. } => {
                noun == ReferenceNoun::Permanent || said == "permanent" || said == noun.name()
            }
            Attached::Equipment => {
                matches!(noun, ReferenceNoun::Permanent | ReferenceNoun::Creature)
            }
            Attached::Fortification => {
                matches!(noun, ReferenceNoun::Permanent | ReferenceNoun::Land)
            }
            Attached::Neither => true,
        }
    }

    /// The words of `text` that mean objects, in order. Reminder text has none.
    fn object_words(&self, text: &str) -> Vec<Words> {
        let lower = text.to_ascii_lowercase();
        let names: Vec<String> = [
            self.name.as_str(),
            self.name.split(", ").next().unwrap_or_default(),
            // Names this object, unless it is one of the pronouns.
            self.this.as_str(),
        ]
        .into_iter()
        .filter(|name| !name.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
        let mut found = Vec::new();
        let mut depth = 0_u32;
        let mut at = 0;
        while let Some(c) = lower[at..].chars().next() {
            match c {
                '(' => depth += 1,
                ')' => depth = depth.saturating_sub(1),
                _ => {}
            }
            let starts_word = c.is_alphanumeric()
                && !lower[..at].ends_with(|c: char| c.is_alphanumeric() || c == '\'');
            let words = (starts_word && depth == 0)
                .then(|| words_at(&lower, at, &names))
                .flatten();
            if let Some(mut words) = words {
                words.quoted = words.kind == Kind::Name && lower[..at].ends_with("named ");
                // The words after "target" in a new object's phrase may hold others.
                at = if words.kind == Kind::New {
                    at + word_of(&lower[at..]).len()
                } else {
                    words.end
                };
                found.push(words);
            } else {
                at += c.len_utf8();
            }
        }
        found
    }
}

impl Named {
    /// The words before `words` that name an object, or as many objects as `words` do.
    fn before(&self, words: Words) -> impl DoubleEndedIterator<Item = Words> {
        self.all.iter().copied().filter(move |earlier| {
            !earlier.quoted
                && earlier.end <= words.start
                && earlier.several == words.several
                // A pronoun with no mark says nothing of what it means.
                && (earlier.kind != Kind::Pronoun
                    || self.spans.iter().any(|span| span.0 == earlier.start))
        })
    }

    fn last_before(&self, words: Words) -> Option<Words> {
        self.before(words).next_back()
    }

    /// The last of them that "that card" may mean: not a token, which is never a card, nor the
    /// object with the ability, which the text calls by its name. "Whenever a creature dealt damage
    /// by this creature this turn dies, create a Zombie creature token and exile that card."
    fn last_that_may_be_a_card(&self, text: &str, words: Words) -> Option<Words> {
        (self.before(words).rev())
            .find(|earlier| {
                let said = &text[earlier.start..earlier.end];
                earlier.kind != Kind::Name && !said.ends_with("token") && !said.ends_with("tokens")
            })
            .or_else(|| self.last_before(words))
    }

    /// The last of them that call the object `noun`: "target creature" for a creature.
    fn last_called(&self, text: &str, words: Words, noun: ReferenceNoun) -> Option<Words> {
        self.before(words).rev().find(|earlier| {
            let said = text[earlier.start..earlier.end].to_lowercase();
            let said = said
                .strip_suffix('s')
                .filter(|_| earlier.several)
                .unwrap_or(&said);
            !matches!(earlier.kind, Kind::Pronoun | Kind::Name)
                && (said.ends_with(&noun.name().to_lowercase())
                    || (said.rsplit(' ').next().and_then(subtype_type))
                        .is_some_and(|types| Some(types) == type_of(noun)))
        })
    }
}

/// `text` without its marks, and the part of it that each mark held with its object.
fn parted(text: &str, named: &[NamedObject]) -> (String, Vec<(usize, usize, NamedObject)>) {
    let mut plain = String::with_capacity(text.len());
    let mut spans = Vec::new();
    let mut open: Vec<(usize, Option<NamedObject>)> = Vec::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        match c {
            OPEN => {
                let object = (chars.next())
                    .and_then(|c| u32::from(c).checked_sub(FIRST))
                    .and_then(|n| named.get(usize::try_from(n).ok()?))
                    .copied();
                open.push((plain.len(), object));
            }
            CLOSE => {
                if let Some((start, Some(object))) = open.pop() {
                    spans.push((start, plain.len(), object));
                }
            }
            c => plain.push(c),
        }
    }
    (plain, spans)
}

/// The words for an object that start at `at` in `text`, which is in lower case.
fn words_at(text: &str, at: usize, names: &[String]) -> Option<Words> {
    let rest = &text[at..];
    let found = |len: usize, kind, several| {
        Some(Words {
            start: at,
            end: at + len,
            kind,
            several,
            quoted: false,
        })
    };
    let ends = |len: usize| !rest[len..].starts_with(|c: char| c.is_alphanumeric());
    for name in names {
        if rest.starts_with(name.as_str()) && ends(name.len()) {
            return found(name.len(), Kind::Name, false);
        }
    }
    let word = word_of(rest);
    let after = rest[word.len()..].strip_prefix(' ');
    match word {
        "it" | "its" => found(word.len(), Kind::Pronoun, false),
        "them" | "they" => found(word.len(), Kind::Pronoun, true),
        "enchanted" | "equipped" | "fortified" => {
            let noun = word_of(after?);
            noun_named(noun)?;
            found(word.len() + 1 + noun.len(), Kind::Attached, false)
        }
        "this" => {
            let noun = word_of(after?);
            SELF_WORDS
                .contains(&noun)
                .then(|| found(word.len() + 1 + noun.len(), Kind::Name, false))?
        }
        "that" | "those" | "the" => {
            let said = word_of(after?);
            let one = noun_named(said).filter(|_| word != "those");
            let several = said
                .strip_suffix('s')
                .and_then(noun_named)
                .filter(|_| word != "that");
            // "That Mountain's controller", of a Mountain the text can call "that land".
            let one = one.or_else(|| {
                (word == "that" && subtype_type(said) == Some(Types::LAND))
                    .then_some(ReferenceNoun::Land)
            });
            found(
                word.len() + 1 + said.len(),
                Kind::Noun(one.or(several)?),
                one.is_none(),
            )
        }
        _ if INTRODUCES.contains(&word) => {
            let mut len = word.len();
            for _ in 0..=BETWEEN {
                // "Target nonartifact, nonblack creature".
                if rest[len..].starts_with(", ") {
                    len += 1;
                }
                let next = word_of(rest[len..].strip_prefix(' ')?);
                if next.is_empty()
                    || matches!(
                        next,
                        "that" | "those" | "the" | "this" | "it" | "its" | "them" | "they"
                    )
                {
                    return None;
                }
                len += 1 + next.len();
                let one = is_noun(next);
                let several = !one && next.strip_suffix('s').is_some_and(is_noun);
                if !one && !several {
                    continue;
                }
                // "A basic land card" is a card.
                while let Some(more) = rest[len..].strip_prefix(' ').map(word_of)
                    && (is_noun(more) || more.strip_suffix('s').is_some_and(is_noun))
                {
                    len += 1 + more.len();
                }
                return found(len, Kind::New, several || rest[..len].ends_with('s'));
            }
            None
        }
        _ => None,
    }
}

/// The word that `text` starts with.
fn word_of(text: &str) -> &str {
    let end = text
        .find(|c: char| !(c.is_alphanumeric() || c == '-' || c == '/' || c == '+'))
        .unwrap_or(text.len());
    &text[..end]
}

fn noun_named(word: &str) -> Option<ReferenceNoun> {
    ReferenceNoun::ALL
        .into_iter()
        .find(|noun| noun.name().eq_ignore_ascii_case(word))
}

/// Whether `word` is a noun for an object: one of [`ReferenceNoun`] or a subtype.
fn is_noun(word: &str) -> bool {
    noun_named(word).is_some() || subtype_type(word).is_some()
}

/// The card type of the subtype `word`: a creature for "knight".
fn subtype_type(word: &str) -> Option<Types> {
    Subtype::ALL
        .iter()
        .find(|subtype| subtype.name().eq_ignore_ascii_case(word))
        .map(|subtype| subtype.card_type())
}

fn type_of(noun: ReferenceNoun) -> Option<Types> {
    match noun {
        ReferenceNoun::Creature => Some(Types::CREATURE),
        ReferenceNoun::Artifact | ReferenceNoun::Equipment | ReferenceNoun::Vehicle => {
            Some(Types::ARTIFACT)
        }
        ReferenceNoun::Enchantment | ReferenceNoun::Aura => Some(Types::ENCHANTMENT),
        ReferenceNoun::Land => Some(Types::LAND),
        ReferenceNoun::Planeswalker => Some(Types::PLANESWALKER),
        ReferenceNoun::Card
        | ReferenceNoun::Spell
        | ReferenceNoun::Permanent
        | ReferenceNoun::Token => None,
    }
}

fn is_this(object: Objects) -> bool {
    matches!(object, Objects::This | Objects::ThisIn(_))
}

/// Whether `filter` says that an object is `noun`, a card type or a subtype, or that it is
/// something else, or `None` when it says neither.
fn admits(filter: Filter, noun: ReferenceNoun, words: &crate::words::Words) -> Option<bool> {
    let types = type_of(noun)?;
    if let Filter::Types(said) = filter {
        Some(said.intersects(types))
    } else if let Filter::SubtypeWord(word) = filter {
        Some(word.read(words).card_type() == types)
    } else if let Filter::All(parts) = filter {
        let said = || parts.iter().map(|&part| admits(part, noun, words));
        said()
            .find(|part| *part == Some(true))
            .or_else(|| said().find(Option::is_some))
            .flatten()
    } else if let Filter::AnyOf(parts) = filter {
        let said = || parts.iter().map(|&part| admits(part, noun, words));
        if said().all(|part| part == Some(false)) {
            Some(false)
        } else {
            said().find(|part| *part == Some(true)).flatten()
        }
    } else {
        None
    }
}
