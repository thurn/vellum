//! What the words that said a token's or a copy's characteristics read as, where a text change on
//! what made it had changed them.
//!
//! A text change on a card changes every use of the word in its text (see [CR 612.1]): "Some continuous
//! effects change an object’s text." So a card whose "Goblin" reads "Elf" and that says "create a 1/1
//! red Goblin creature token" creates an Elf. The definition of the token stays the one its creator
//! lists, and what the changed words read as is kept beside it among the additions
//! ([`Addition::read_colors`], [`Addition::read_subtype`]), so that it is copied with the rest (see
//! [CR 111.3]): "they define the token's copiable values."
//!
//! Implements: none. The parent module declares the rules of copiable values.
//!
//! [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
//! [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use vellum_card::{
    BasicLandTypes, Colors, CopyChange, Face, Keywords, Subtype, SubtypeWord, Subtypes, Types,
    Words,
};

use super::Copiable;
use super::additions::{Addition, AdditionList as _};
use crate::fixed::Full;
use crate::ids::CardId;
use crate::layout::Layout;
use crate::stack::AS_PRINTED;
use crate::subtypes::GameSubtypes;
use crate::table::GameTable;

/// What each subtype that the exception `addition` names reads as through `words`, by the game's
/// numbers and in the exception's order: nothing where every one reads as printed.
#[cold]
#[inline(never)]
pub(super) fn subtypes_of<C: CardId>(
    addition: Addition<C>,
    t: &GameTable,
    words: &Words,
) -> Vec<Option<u8>> {
    let named: Vec<Subtype> = addition.changes(t).iter().filter_map(subtype_in).collect();
    let read = |subtype| SubtypeWord::new(subtype).read(words);
    if named.iter().all(|&subtype| read(subtype) == subtype) {
        return Vec::new();
    }
    (named.into_iter())
        .map(|subtype| t.subtypes().number_of(read(subtype)))
        .collect()
}

/// The subtype that a change of a copy exception names.
fn subtype_in(change: &CopyChange) -> Option<Subtype> {
    match *change {
        CopyChange::AddSubtype(subtype)
        | CopyChange::CreatureType(subtype)
        | CopyChange::OnlySubtype(subtype) => Some(subtype),
        CopyChange::PowerToughness(..)
        | CopyChange::SourcePowerToughness
        | CopyChange::GroupPowerToughness
        | CopyChange::HalfLastPowerToughnessUp
        | CopyChange::Colors(_)
        | CopyChange::AddColors(_)
        | CopyChange::KeepColors
        | CopyChange::AddCardTypes(_)
        | CopyChange::SetCardTypes(_)
        | CopyChange::Name(_)
        | CopyChange::WithoutSupertypes(_)
        | CopyChange::WithSupertypes(_)
        | CopyChange::Has(_)
        | CopyChange::WithoutSoulbond
        | CopyChange::AddKeywords(_)
        | CopyChange::WithoutManaCost
        | CopyChange::StartingLoyalty(_)
        | CopyChange::StartingLoyaltyOfSacrificed
        | CopyChange::IfCreature { .. }
        | CopyChange::IfNotCreature(_) => None,
    }
}

/// The subtypes `face` prints, in the order its name has them, and then the others.
fn printed_in_order(face: &Face, name: &str) -> Vec<Subtype> {
    let mut printed: Vec<_> = face.subtypes.read(&Words::NONE).iter().collect();
    printed.sort_by_key(|subtype| name.find(subtype.name()).unwrap_or(usize::MAX));
    printed
}

/// The name of a token that nothing names and that has these subtypes (see [CR 111.4]): "If the spell or
/// ability doesn’t specify the name of the token, its name is the same as its subtype(s) plus the
/// word “Token.”"
///
/// [CR 111.4]: https://yawgatog.com/resources/magic-rules/#R1114
fn token_name(subtypes: &[Subtype]) -> String {
    let mut name = String::new();
    for subtype in subtypes {
        name.push_str(subtype.name());
        name.push(' ');
    }
    name + "Token"
}

/// `name` for as long as the process runs. Every name in the engine is a static string, and there
/// are only as many of these as combinations of subtypes that text changes give tokens, and as
/// names that a game's few name stickers make.
pub(crate) fn kept(name: String) -> &'static str {
    static NAMES: Mutex<BTreeMap<String, &'static str>> = Mutex::new(BTreeMap::new());
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(&kept) = names.get(&name) {
        return kept;
    }
    let kept: &'static str = Box::leak(name.clone().into_boxed_str());
    names.insert(name, kept);
    kept
}

impl<L: Layout> Copiable<L> {
    /// These values, those of a token's definition, as the text of its creator defines them, where
    /// that text has the changes `words` (see CR 111.3). A color or a subtype that the token prints
    /// is a word of its creator's text. One test while the text is as printed.
    ///
    /// # Errors
    ///
    /// [`Full`] past what the layout holds ([`Layout::Additions`]).
    #[inline]
    pub fn read_through(self, t: &GameTable, words: &Words) -> Result<Copiable<L>, Full> {
        if words.is_none() {
            Ok(self)
        } else {
            self.read_changed(t, words)
        }
    }

    /// [`Copiable::read_through`] where some word reads otherwise.
    #[cold]
    #[inline(never)]
    fn read_changed(self, t: &GameTable, words: &Words) -> Result<Copiable<L>, Full> {
        debug_assert!(self.additions.is_empty(), "a token's definition alone");
        let face = self.face(t);
        let mut values = self;
        let colors = words.colors_of(face.colors);
        if colors != face.colors {
            values = values.with_addition(Addition::read_colors(colors))?;
        }
        // A changeling's types are no words, and `SubtypeWords::read` keeps them.
        if face.subtypes.read(words) != face.subtypes.read(&Words::NONE) {
            let mut read = Vec::new();
            for subtype in printed_in_order(face, self.name(t)) {
                let subtype = SubtypeWord::new(subtype).read(words);
                if !read.contains(&subtype) {
                    read.push(subtype);
                    let number = t.subtypes().number_of(subtype);
                    values = values.with_addition(Addition::read_subtype(number))?;
                }
            }
        }
        Ok(values)
    }

    /// The number of the set of words that the abilities of these values, a token's, are read through
    /// ([`Addition::read_words`]), or [`AS_PRINTED`] where they are read as printed.
    #[inline]
    pub(crate) fn words_kept(&self) -> u8 {
        (self.additions.iter())
            .find_map(Addition::words_read)
            .unwrap_or(AS_PRINTED)
    }

    /// The colors that a token has in place of its definition's ([`Addition::read_colors`]).
    pub(super) fn own_colors_read(self) -> Option<Colors> {
        self.additions.iter().next()?.colors_read()
    }

    /// What the words of a token's type line read as, in order ([`Copiable::read_through`]). None
    /// where they read as printed.
    fn own_subtypes_read(&self) -> impl Iterator<Item = Option<u8>> + '_ {
        (self.additions.iter())
            .skip_while(|addition| addition.colors_read().is_some())
            .map_while(Addition::subtype_read)
    }

    /// Whether these are the values of a token whose type line reads otherwise than its definition
    /// prints it, since a text change changed its creator's words.
    #[inline]
    pub fn reads_own_subtypes(self) -> bool {
        self.own_subtypes_read().next().is_some()
    }

    /// The subtypes these values have before any exception, read through the text changes `words` of
    /// the object that has them: those of the face that is up, or those a token has in their place.
    pub fn own_subtypes(self, t: &GameTable, words: &Words) -> GameSubtypes {
        if self.reads_own_subtypes() {
            return self
                .own_subtypes_named(t)
                .fold(GameSubtypes::NONE, |set, subtype| {
                    let read = SubtypeWord::new(subtype).read(words);
                    set.union(t.subtypes().of(Subtypes::NONE.with(read)))
                });
        }
        if words.is_none() {
            self.subtypes(t)
        } else {
            t.subtypes().of(self.face(t).subtypes.read(words))
        }
    }

    /// The basic land types of a land token whose type line reads otherwise than printed, read
    /// through the text changes `words` of the token. None for any other values, whose basic land
    /// types are those of their face.
    pub fn own_land_types(self, t: &GameTable, words: &Words) -> Option<BasicLandTypes> {
        if !self.reads_own_subtypes() || !self.face(t).types.intersects(Types::LAND) {
            return None;
        }
        let subtypes = self.own_subtypes(t, words);
        let types = BasicLandTypes::SUBTYPES.into_iter();
        Some(
            types
                .filter(|&(_, subtype)| subtypes.contains(t.subtypes(), subtype))
                .fold(BasicLandTypes::NONE, |set, (land, _)| set.union(land)),
        )
    }

    /// The intrinsic mana that the basic land types `types` give these values besides that of the
    /// types their face prints (see [CR 305.6]).
    ///
    /// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
    pub fn mana_beside_printed(self, t: &GameTable, types: BasicLandTypes) -> Keywords {
        let printed = BasicLandTypes::of(self.face(t).subtypes.read(&Words::NONE));
        types.minus(printed).mana()
    }

    /// [`Copiable::own_subtypes_read`] by name. A creature type that no card of the game names is
    /// the one that stands for all of those.
    fn own_subtypes_named(self, t: &GameTable) -> impl Iterator<Item = Subtype> {
        let read: Vec<_> = self.own_subtypes_read().collect();
        let numbers = t.subtypes();
        (read.into_iter()).filter_map(move |n| match n {
            Some(n) => numbers.subtype(n),
            None => numbers.unnamed_creature_type(),
        })
    }

    /// The name that a token which nothing names has from the subtypes it reads as, if its type line
    /// reads otherwise than printed (see CR 111.4). A token whose creator names it keeps that name:
    /// a name is no word of a text (see CR 612.2).
    pub(super) fn name_read(self, t: &GameTable) -> Option<&'static str> {
        if !self.reads_own_subtypes() {
            return None;
        }
        let printed = t.def(self.card).face_name(self.face);
        if token_name(&printed_in_order(self.face(t), printed)) != printed {
            return None;
        }
        let subtypes: Vec<_> = self.own_subtypes_named(t).collect();
        Some(kept(token_name(&subtypes)))
    }

    /// What the subtypes named by the exception at `place` among the additions read as, in its
    /// order. None where they read as printed.
    pub(super) fn subtypes_read_for(&self, place: usize) -> impl Iterator<Item = Option<u8>> + '_ {
        (self.additions.iter())
            .skip(place + 1)
            .map_while(Addition::subtype_read)
    }

    /// The changes that `addition`, the one at `place`, makes, each with what the subtype it names
    /// read as where that was not as printed.
    pub(super) fn changes_read(
        &self,
        place: usize,
        addition: Addition<L::Card>,
        t: &GameTable,
    ) -> impl Iterator<Item = (&'static CopyChange, Option<Option<u8>>)> + '_ {
        let mut read = self.subtypes_read_for(place);
        (addition.changes(t).iter()).map(move |change| {
            let read = subtype_in(change).and_then(|_| read.next());
            (change, read)
        })
    }
}
