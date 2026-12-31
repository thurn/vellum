//! The names of an object with name stickers on it, which add their words to whatever name it has
//! otherwise.
//!
//! Implements: CR 123.6, CR 612.9

use std::collections::BTreeSet;
use std::sync::{Mutex, PoisonError};

use vellum_card::{Face, StickerFace, StickerKind};

use crate::copiable::Copiable;
use crate::copiable::reading::kept;
use crate::effects::Placed;
use crate::filter::UNLISTED_NAME;
use crate::layout::Layout;
use crate::object::ObjectRef;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The names an object has: the second only for a split card or a Room, and none for a nameless
/// object.
type Names = [Option<&'static str>; 2];

/// Whether `token` is a blank line of a printed name, which is no word of it ([CR 123.6a]): "Blank
/// lines, such as the one in “Wolf in ________ Clothing,” are not considered words in a card’s
/// name."
///
/// [CR 123.6a]: https://yawgatog.com/resources/magic-rules/#R1236a
fn is_blank(token: &str) -> bool {
    token.bytes().all(|letter| letter == b'_')
}

/// How many words `name` has ([CR 123.6a]): "a “word” in an object’s name is any series of non-space
/// characters that are separated from other non-space characters by one or more spaces."
///
/// [CR 123.6a]: https://yawgatog.com/resources/magic-rules/#R1236a
fn words_in(name: &str) -> u16 {
    let words = name.split_whitespace().filter(|token| !is_blank(token));
    u16::try_from(words.count()).unwrap_or(u16::MAX)
}

/// The words of name stickers in timestamp order, each with how many words are before it.
pub(crate) type Added = &'static [(&'static str, u16)];

/// `words` for as long as the process runs, as [`kept`] keeps a name.
pub(super) fn kept_words(words: Vec<(&'static str, u16)>) -> Added {
    static WORDS: Mutex<BTreeSet<Added>> = Mutex::new(BTreeSet::new());
    if words.is_empty() {
        return &[];
    }
    let mut kept = WORDS.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&found) = kept.get(words.as_slice()) {
        return found;
    }
    let leaked: Added = words.leak();
    kept.insert(leaked);
    leaked
}

/// `name` with each of the `stickers`' words added in turn.
pub(crate) fn with_stickers(name: &str, stickers: Added) -> String {
    (stickers.iter()).fold(name.to_owned(), |name, &(added, after)| {
        said_with(&name, added, after)
    })
}

/// The names that the `stickers` would turn into `name`.
pub(crate) fn before_stickers(name: &str, stickers: Added) -> Vec<String> {
    (stickers.iter().rev()).fold(vec![name.to_owned()], |names, &(added, after)| {
        (names.iter())
            .flat_map(|name| without_words(name, added, after))
            .collect()
    })
}

/// The names that `added` after `after` words would turn into `name`: without the words, or with
/// the blank line that they filled.
fn without_words(name: &str, added: &str, after: u16) -> Vec<String> {
    let said: Vec<&str> = name.split_whitespace().collect();
    let words: Vec<&str> = added.split_whitespace().collect();
    let mut before = Vec::new();
    for at in 0..=said.len().saturating_sub(words.len()) {
        if said[at..].starts_with(&words) {
            for blank in [None, Some("_____")] {
                let rest = (said[..at].iter().copied())
                    .chain(blank)
                    .chain(said[at + words.len()..].iter().copied());
                let one = rest.collect::<Vec<_>>().join(" ");
                if said_with(&one, added, after) == name && !before.contains(&one) {
                    before.push(one);
                }
            }
        }
    }
    before
}

/// `name` with `added` after its first `after` words ([CR 123.6c]): "If there are fewer words in the
/// object’s current name, the word on that sticker is added at the end of its name instead." It
/// goes on a blank line at that place, if there is one.
///
/// [CR 123.6c]: https://yawgatog.com/resources/magic-rules/#R1236c
fn with_words(name: &str, added: &str, after: u16) -> &'static str {
    kept(said_with(name, added, after))
}

fn said_with(name: &str, added: &str, after: u16) -> String {
    let mut tokens = name.split_whitespace().peekable();
    let mut said = Vec::new();
    let mut before = 0;
    while before < after
        && let Some(token) = tokens.next()
    {
        before += u16::from(!is_blank(token));
        said.push(token);
    }
    tokens.next_if(|token| is_blank(token));
    said.push(added);
    said.extend(tokens);
    said.join(" ")
}

/// `names` with a sticker's words added to each ([CR 612.9]): "A name sticker on a permanent or on a
/// card not on the battlefield creates a continuous effect that adds a word to the text that
/// represents the object’s name." A name that no card of the game has
/// ([`UNLISTED_NAME`]) stays one, since the game does not know its words.
///
/// [CR 612.9]: https://yawgatog.com/resources/magic-rules/#R6129
fn with_sticker(names: Names, added: &'static str, after: u16) -> Names {
    // CR 123.6b: "If that object has no name, its name becomes the word added by the name
    // sticker."
    if names == [None, None] {
        return [Some(added), None];
    }
    names.map(|name| {
        name.map(|name| match name {
            UNLISTED_NAME => name,
            name => with_words(name, added, after),
        })
    })
}

/// `names` as a card writes them.
fn written(names: Names) -> &'static str {
    match names {
        [Some(first), Some(second)] => kept(format!("{first} // {second}")),
        [one, other] => one.or(other).unwrap_or_default(),
    }
}

impl<L: Layout> State<L> {
    /// The names of the object in `slot` as its name stickers and `set`, the name an effect sets with
    /// its timestamp, leave them, or none where neither changes its names ([CR 123.6c]): "start
    /// with the object’s copiable values, then apply each name sticker’s effect and each other
    /// text-changing effect in timestamp order." A name that is set takes away every earlier word
    /// (see CR 612.8).
    ///
    /// [CR 123.6c]: https://yawgatog.com/resources/magic-rules/#R1236c
    pub(super) fn stickered_names(
        &self,
        t: &GameTable,
        slot: L::Slot,
        set: Option<(u16, &'static str)>,
    ) -> Names {
        let stickers = self.name_stickers_since(slot, set);
        if stickers.is_empty() {
            return [set.map(|(_, name)| name), None];
        }
        (stickers.iter()).fold(self.names_before(t, slot, set), |names, &(words, after)| {
            with_sticker(names, words, after)
        })
    }

    /// The names that the card in `slot` would have as a spell with the copiable values `spell`:
    /// its name stickers go with it from a public zone (see [CR 123.5]) and add their words to the
    /// name of the face being cast ([CR 123.6c]).
    ///
    /// [CR 123.5]: https://yawgatog.com/resources/magic-rules/#R1235
    /// [CR 123.6c]: https://yawgatog.com/resources/magic-rules/#R1236c
    pub fn names_as_spell(&self, t: &GameTable, slot: L::Slot, spell: Copiable<L>) -> Names {
        let own = spell.names(t);
        if !t.can(Capability::SetsNames) {
            return own;
        }
        (self.name_stickers_since(slot, None).iter()).fold(own, |names, &(words, after)| {
            with_sticker(names, words, after)
        })
    }

    /// Whether the card in `slot` would have the name `name` if cast with `face`
    /// ([`Copiable::has_name_as_spell`]), with the words of its name stickers.
    pub fn has_name_as_spell(&self, t: &GameTable, slot: L::Slot, face: &Face, name: &str) -> bool {
        let card = self.copiable(slot);
        if !t.can(Capability::SetsNames) || !self.is_stickered(slot, Some(StickerKind::Name)) {
            return card.has_name_as_spell(t, face, name);
        }
        let def = t.def(card.card());
        def.face_ixs()
            .find(|&index| std::ptr::eq(def.face(index), face))
            .is_some_and(|index| {
                self.names_as_spell(t, slot, card.turned(t, index))
                    .contains(&Some(name))
            })
    }

    /// The whole name of the object in `slot` as effects and its name stickers leave it, if they
    /// change it: the two names of a split card or a Room as on the card.
    pub fn stickered_name(&self, t: &GameTable, slot: L::Slot) -> Option<&'static str> {
        let names = self.names_changed(t, slot);
        names[0].is_some().then(|| written(names))
    }

    /// The names that the name stickers of the object in `slot` add to.
    fn names_before(
        &self,
        t: &GameTable,
        slot: L::Slot,
        set: Option<(u16, &'static str)>,
    ) -> Names {
        match set {
            Some((_, name)) => [Some(name), None],
            None => self.copiable(slot).names(t),
        }
    }

    /// The words of each name sticker on the object in `slot` that is later than the name `set`, and
    /// how many words are before them, in timestamp order. Only an object in a public zone has any
    /// (see CR 123.5).
    pub(super) fn name_stickers_since(
        &self,
        slot: L::Slot,
        set: Option<(u16, &'static str)>,
    ) -> Vec<(&'static str, u16)> {
        if !self.is_stickered(slot, Some(StickerKind::Name)) {
            return Vec::new();
        }
        (self.stickers(slot).into_iter())
            .filter(|placed| set.is_none_or(|(timestamp, _)| timestamp < placed.timestamp))
            .filter_map(|placed: Placed| match placed.printed().face {
                StickerFace::Name(words) => Some((words, placed.after)),
                StickerFace::Art(_) | StickerFace::Ability(_) | StickerFace::PowerToughness(..) => {
                    None
                }
            })
            .collect()
    }

    /// The names that the object `object` could have with its latest name sticker, the one being
    /// placed on it, by how many of its other words go before the sticker ([CR 123.6b]): "That
    /// word can be added at the beginning of the object’s name or after any number of the other
    /// words that are currently in its name." The two names of a split card take it at the same
    /// place and are written as on the card.
    ///
    /// [CR 123.6b]: https://yawgatog.com/resources/magic-rules/#R1236b
    pub fn names_with_new_sticker(&self, t: &GameTable, object: ObjectRef<L>) -> Vec<&'static str> {
        let slot = object.slot;
        let set = (self.object(slot).on_battlefield())
            .then(|| self.name_set_now(t, slot))
            .flatten();
        let mut stickers = self.name_stickers_since(slot, set);
        let Some((words, _)) = stickers.pop() else {
            return Vec::new();
        };
        let current = (stickers.iter())
            .fold(self.names_before(t, slot, set), |names, &(words, after)| {
                with_sticker(names, words, after)
            });
        let most = current.iter().flatten().map(|name| words_in(name)).max();
        (0..=most.unwrap_or(0))
            .map(|after| written(with_sticker(current, words, after)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{with_words, words_in};

    #[test]
    fn a_word_goes_after_whole_words_and_on_a_blank_line() {
        assert_eq!(words_in("_____ _____ Rocketship"), 1);
        assert_eq!(words_in("Narrow-Minded Baloney's"), 2);
        assert_eq!(
            with_words("Make a _____ Splash", "Hot Dog", 2),
            "Make a Hot Dog Splash"
        );
        assert_eq!(
            with_words("Make a _____ Splash", "Big", 0),
            "Big Make a _____ Splash"
        );
        assert_eq!(
            with_words("_____ _____ Rocketship", "Big", 0),
            "Big _____ Rocketship"
        );
        assert_eq!(
            with_words("Big _____ Rocketship", "Red", 1),
            "Big Red Rocketship"
        );
        assert_eq!(with_words("Bear", "Big", 9), "Bear Big");
    }
}
