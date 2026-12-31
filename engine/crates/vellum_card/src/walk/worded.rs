//! Whether the abilities of a card name a word that a text change has changed.

use std::cell::Cell;

use super::Node;
use crate::characteristics::{Colors, Subtypes};
use crate::continuous::{Governed, Modification, Protection, Replaced};
use crate::definition::CardDef;
use crate::effect::CopyChange;
use crate::filter::Filter;
use crate::words::{ColorWords, SubtypeWord, Words};

/// Whether `words` read one of `subtypes`, those that a text names, as another.
fn changes_one(words: &Words, subtypes: Subtypes) -> bool {
    (subtypes.iter()).any(|subtype| SubtypeWord::new(subtype).read(words) != subtype)
}

/// Whether `words` read `named`, color words of a text, as other colors.
fn changes_colors(words: &Words, named: ColorWords) -> bool {
    named.read(words) != named.read(&Words::NONE)
}

/// Whether `words` read a color that `protection` names as another. A filter it holds is met by the
/// walk.
fn changes_protection(words: &Words, protection: &Protection) -> bool {
    match protection {
        Protection::ColorWords(colors) => changes_colors(words, *colors),
        Protection::Sparing(protection, _) => changes_protection(words, protection),
        Protection::From(_)
        | Protection::ColorsOf(_)
        | Protection::CardTypesOf(_)
        | Protection::ManaValuesOf(_)
        | Protection::ChosenColor
        | Protection::SourceChosenColor
        | Protection::OutsideCommanderIdentity
        | Protection::ChosenName
        | Protection::ColorlessOrChosenColor
        | Protection::ArtifactOrChosenColor
        | Protection::PermanentsCastThisTurn => false,
    }
}

/// Whether `words` read a color that one of `modifications` names as another.
fn changes_modifications(words: &Words, modifications: &[Modification]) -> bool {
    modifications.iter().any(|modification| {
        if let Modification::LoseProtectionFrom(colors)
        | Modification::SetColorWords(colors)
        | Modification::AddColorWords(colors) = *modification
        {
            changes_colors(words, colors)
        } else if let Modification::AddProtection(protection) = modification {
            changes_protection(words, protection)
        } else {
            false
        }
    })
}

impl CardDef {
    /// Whether the text of the card's abilities and copy exceptions names a color, a land type or a
    /// creature type that `words` read as another, less what its type line and its color say. The
    /// colors and the type line of a token that an ability creates are words of the ability
    /// (see [CR 612.1]), and so is what that token's own abilities name.
    ///
    /// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
    pub fn abilities_name_changed(&'static self, words: &Words) -> bool {
        if words.is_none() {
            return false;
        }
        // The card, then each token that a text here creates, which may be one of these again.
        let mut texts = vec![self];
        let mut at = 0;
        while let Some(&text) = texts.get(at) {
            if text.names_changed(words) {
                return true;
            }
            let mut made_changed = false;
            text.creates(&mut |made| {
                if !texts.iter().any(|had| std::ptr::eq(*had, made)) {
                    let line = |face: &crate::Face| {
                        words.colors_of(face.colors) != Colors(face.colors.0)
                            || face.subtypes.read(words) != face.subtypes.read(&Words::NONE)
                    };
                    made_changed |= made.faces.iter().any(line);
                    texts.push(made);
                }
            });
            if made_changed {
                return true;
            }
            at += 1;
        }
        false
    }

    /// [`CardDef::abilities_name_changed`] less the tokens that the abilities create.
    fn names_changed(&self, words: &Words) -> bool {
        let named = Cell::new(false);
        let note = |changed: bool| named.set(named.get() || changed);
        self.given_subtypes(&mut |given| note(changes_one(words, given)));
        self.walk(&mut |node| match node {
            Node::Filter(&Filter::SubtypeWord(word)) => {
                note(word.read(words) != word.printed());
            }
            Node::Filter(&(Filter::ColorWords(colors) | Filter::ManaCostHasColor(colors))) => {
                note(changes_colors(words, colors));
            }
            Node::Filter(_)
            | Node::Amount(_)
            | Node::Condition(_)
            | Node::Objects(_)
            | Node::Players(_)
            | Node::PlacedCounter(_) => {}
        });
        for face in self.faces {
            note(changes_one(words, face.keywords.landwalk()));
            for change in face.excepts.iter().flat_map(|exception| exception.0) {
                if let CopyChange::Colors(colors) | CopyChange::AddColors(colors) = *change {
                    note(changes_colors(words, colors));
                }
            }
            for ability in face.abilities.iter().chain(face.grants) {
                if let Some(spec) = ability.layer() {
                    note(changes_modifications(words, spec.modifications));
                }
                for effect in ability.data_effects() {
                    note(effect.any(&|part| changes_modifications(words, part.modifications())));
                }
                if let Some(Governed::PlayerProtection(protection)) =
                    ability.rule().map(|rule| &rule.what)
                {
                    note(changes_protection(words, protection));
                }
                if let Some(Governed::BlockDespite(walks)) = ability.rule().map(|rule| rule.what) {
                    note(changes_one(words, walks.landwalk()));
                }
                match ability.replacement().map(|r| r.replaces) {
                    Some(Replaced::TokensOfSubtype { subtype, .. }) => {
                        note(changes_one(words, Subtypes::of(&[subtype])));
                    }
                    Some(Replaced::TokensOfSubtypes(subtypes)) => {
                        note(changes_one(words, Subtypes::of(subtypes)));
                    }
                    _ => {}
                }
            }
        }
        named.get()
    }
}
