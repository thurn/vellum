//! Additions: the copy exceptions an object's copiable values carry beside the face they are
//! read from ([`crate::query::Copiable`]).
//!
//! Implements: none. Stores exceptions to copiable values by their definition and index.
//!
//! A copy keeps its exceptions (see [CR 707.9b]): "Some copy effects modify a characteristic as
//! part of the copying process. The final set of values for that characteristic becomes part of the copiable values of the
//! copy." So an exception is copied with the values it changed, and a copy of a copy has the
//! exceptions of both. An addition names an exception by the card whose face lists it
//! ([`vellum_card::Face::excepts`]) and its place in that list, never by its values, so a
//! [`Small`](crate::Small) game keeps one in two bytes and the values stay the vocabulary's.
//!
//! A merged permanent's values are made the same way (see [CR 702.140e]): "A mutated permanent has
//! all abilities of each card and token that represents it. Its other characteristics are
//! derived from the topmost card or token." Its values are its top card's
//! face, and an addition for each card under it says the permanent has every ability of that
//! card's face ([`Addition::every_ability`]).
//!
//! A copy that an epic ability makes lacks that ability, which an addition of its own says
//! ([`Addition::without_epic`]).
//!
//! A token whose creator defined its power and toughness as two numbers keeps each in an
//! addition of its own ([`Addition::defined`]), so that a copy of the token has them (see
//! [CR 707.2]). One whose color and creature type its creator chose keeps both in one addition
//! ([`Addition::chosen`]), for the same reason.
//!
//! Where a text change on what made a token or a copy changed a word that says its characteristics
//! ("a 1/1 red Goblin creature token", "except it's a Spirit"), what the word read as is kept too
//! ([`Addition::read_colors`], [`Addition::read_subtype`]). Those at the start of the list are for
//! the token's own color and type line, and those right after an exception are for the subtypes that
//! exception names, in its order. A token whose own abilities name a changed word has one more, which
//! names the words they are read through ([`Addition::read_words`]).
//!
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
//! [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
//! [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e

use std::fmt::Debug;
use std::hash::Hash;

use vellum_card::{Colors, CopyChange, ExceptIx, FaceIx};

use crate::fixed::Full;
use crate::ids::CardId;
use crate::table::GameTable;

/// One copy exception among an object's copiable values: the [`ExceptIx`] of a face of the
/// card at a game index. Only a front or a back face lists exceptions, which is all the byte
/// beside the card has room to say.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Addition<C: CardId> {
    card: C,
    /// The exception's index, with [`Addition::BACK`] set for one of the back face.
    entry: u8,
}

impl<C: CardId> Addition<C> {
    /// The bit of [`Addition::entry`] that says the exception is the back face's.
    const BACK: u8 = 1 << 7;
    /// The index [`Addition::entry`] holds for an addition that is no exception but every
    /// ability of the face ([`Addition::every_ability`]).
    const EVERY: u8 = Addition::<C>::BACK - 1;
    /// The index of an addition that is a defined power, whose [`Addition::card`] holds the
    /// number and names no card.
    const POWER: u8 = Addition::<C>::EVERY - 1;
    /// [`Addition::POWER`] for a defined toughness.
    const TOUGHNESS: u8 = Addition::<C>::POWER - 1;
    /// The index of an addition that takes epic away ([`Addition::without_epic`]).
    const EPIC: u8 = Addition::<C>::TOUGHNESS - 1;
    /// The first index of an addition that is a token's chosen color and creature type
    /// ([`Addition::chosen`]), one index for each color of [`Colors::EACH`], whose
    /// [`Addition::card`] holds the game's number for the type and names no card.
    const CHOSEN: u8 = Addition::<C>::EPIC - 5;
    /// The index of an addition that is the colors a token's color words read as
    /// ([`Addition::read_colors`]), whose [`Addition::card`] holds the set and names no card.
    const READ_COLORS: u8 = Addition::<C>::CHOSEN - 1;
    /// The index of an addition that is the subtype a word read as ([`Addition::read_subtype`]),
    /// whose [`Addition::card`] holds the game's number for it and names no card.
    const READ_SUBTYPE: u8 = Addition::<C>::READ_COLORS - 1;
    /// The index of an addition that names the changed words a token's own abilities are read
    /// through ([`Addition::read_words`]), whose [`Addition::card`] holds the number of the set and
    /// names no card.
    const READ_WORDS: u8 = Addition::<C>::READ_SUBTYPE - 1;
    /// How many exceptions of a face the byte numbers.
    const EXCEPTIONS: u8 = Addition::<C>::READ_WORDS;
    /// The number [`Addition::chosen`] and [`Addition::read_subtype`] keep for a creature type
    /// that no card of the game names: the game numbers its subtypes below it.
    const NO_TYPE: usize = 254;
    /// What a defined number is stored above, so that the least of them is the card index 0:
    /// a [`Small`](crate::Small) game's card indices end at 254 (`-127..=127`), and a
    /// [`Large`](crate::Large) game's at 65,534 (`-32,767..=32,767`).
    #[allow(
        clippy::cast_possible_wrap,
        reason = "CardId::COUNT is at most u16::MAX"
    )]
    const BIAS: i64 = (C::COUNT / 2) as i64;

    /// The exception at `except` of the face `face` of the card at `card`.
    ///
    /// # Panics
    ///
    /// If `face` is neither the front nor the back face, or `except` is past the 116 the byte
    /// numbers: a face lists a handful.
    #[must_use]
    pub fn new(card: C, face: FaceIx, except: ExceptIx) -> Addition<C> {
        assert!(
            except.get() < Addition::<C>::EXCEPTIONS,
            "an exception index past 115"
        );
        Addition {
            card,
            entry: Addition::<C>::back(face) | except.get(),
        }
    }

    /// The exception at `except` that the face `face` of the card at `card` lists, as an
    /// ability of that face names it. A Room with both doors unlocked or neither lists the
    /// exceptions of the half that has them (see [CR 709.5]), so the addition is that half's.
    ///
    /// # Panics
    ///
    /// As [`Addition::new`] does.
    ///
    /// [CR 709.5]: https://yawgatog.com/resources/magic-rules/#R7095
    #[must_use]
    pub fn listed(t: &GameTable, card: C, face: FaceIx, except: ExceptIx) -> Addition<C> {
        let face = if face == FaceIx::FUSED || face == FaceIx::LOCKED {
            if t.def(card).face(FaceIx::FRONT).excepts.is_empty() {
                FaceIx::BACK
            } else {
                FaceIx::FRONT
            }
        } else {
            face
        };
        Addition::new(card, face, except)
    }

    /// Every ability of the face `face` of the card at `card`: what a card under a merged
    /// permanent adds to its values (see [CR 702.140e]): "A mutated permanent has all abilities of
    /// each card and token that represents it." It changes nothing else, so
    /// [`Addition::changes`] has none.
    ///
    /// # Panics
    ///
    /// If `face` is neither the front nor the back face.
    ///
    /// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
    #[must_use]
    pub fn every_ability(card: C, face: FaceIx) -> Addition<C> {
        Addition {
            card,
            entry: Addition::<C>::back(face) | Addition::<C>::EVERY,
        }
    }

    /// "Except for its epic ability", of a copy of the spell with the face `face` of the card at
    /// `card` that its epic ability makes (see [CR 702.50a]). It changes no other value.
    ///
    /// # Panics
    ///
    /// If `face` is neither the front nor the back face.
    ///
    /// [CR 702.50a]: https://yawgatog.com/resources/magic-rules/#R70250a
    #[must_use]
    pub fn without_epic(card: C, face: FaceIx) -> Addition<C> {
        Addition {
            card,
            entry: Addition::<C>::back(face) | Addition::<C>::EPIC,
        }
    }

    /// Whether it takes epic away ([`Addition::without_epic`]).
    #[inline]
    pub fn is_without_epic(self) -> bool {
        self.entry & !Addition::<C>::BACK == Addition::<C>::EPIC
    }

    /// The base `stat` of a token, `value`, as the effect creating it defines it (see
    /// [CR 111.3]): "The characteristic values defined this way are functionally equivalent to the
    /// characteristic values that are printed on a card; for example, they define the token's
    /// copiable values."
    ///
    /// # Errors
    ///
    /// [`Full`] if `value` is outside what the layout's card index holds (`-127..=127` in
    /// [`Small`](crate::Small), `-32,767..=32,767` in [`Large`](crate::Large)).
    ///
    /// [CR 111.3]: https://yawgatog.com/resources/magic-rules/#R1113
    pub fn defined(stat: DefinedStat, value: i64) -> Result<Addition<C>, Full> {
        let bias = Addition::<C>::BIAS;
        if !(-bias..=bias).contains(&value) {
            return Err(Full::here());
        }
        let stored = usize::try_from(value + bias).map_err(|_| Full::here())?;
        Ok(Addition {
            card: C::from_index(stored),
            entry: match stat {
                DefinedStat::Power => Addition::<C>::POWER,
                DefinedStat::Toughness => Addition::<C>::TOUGHNESS,
            },
        })
    }

    /// The number it defines, if it is one ([`Addition::defined`]).
    #[inline]
    pub fn defined_value(self) -> Option<(DefinedStat, i64)> {
        let stat = match self.entry {
            entry if entry == Addition::<C>::POWER => DefinedStat::Power,
            entry if entry == Addition::<C>::TOUGHNESS => DefinedStat::Toughness,
            _ => return None,
        };
        let stored = i64::try_from(self.card.index()).unwrap_or(0);
        Some((stat, stored - Addition::<C>::BIAS))
    }

    /// The color and the creature type, by the game's number for it, that a token's creator chose
    /// for it (see CR 111.3), or none for a type that no card of the game names. A color that is no single one is
    /// kept as the first.
    #[must_use]
    pub fn chosen(color: Colors, creature_type: Option<u8>) -> Addition<C> {
        let place = (0..).zip(Colors::EACH).find(|&(_, c)| c == color);
        Addition {
            card: C::from_index(creature_type.map_or(Self::NO_TYPE, usize::from)),
            entry: Addition::<C>::CHOSEN + place.map_or(0, |(place, _)| place),
        }
    }

    /// The color and the creature type it holds, if it is one ([`Addition::chosen`]).
    #[inline]
    pub fn chosen_qualities(self) -> Option<(Colors, Option<u8>)> {
        let place = self.entry.checked_sub(Addition::<C>::CHOSEN)?;
        let color = *Colors::EACH.get(usize::from(place))?;
        let number = u8::try_from(self.card.index()).ok();
        let creature_type = number.filter(|&n| usize::from(n) != Self::NO_TYPE);
        Some((color, creature_type))
    }

    /// The colors that a token has in place of those its definition prints, since a text change on
    /// its creator changed a color word that said them (see [CR 612.1]).
    ///
    /// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
    #[must_use]
    pub fn read_colors(colors: Colors) -> Addition<C> {
        Addition {
            card: C::from_index(usize::from(colors.0)),
            entry: Addition::<C>::READ_COLORS,
        }
    }

    /// The colors it holds, if it is some ([`Addition::read_colors`]).
    #[inline]
    pub fn colors_read(self) -> Option<Colors> {
        let colors = u8::try_from(self.card.index()).ok()?;
        (self.entry == Addition::<C>::READ_COLORS).then_some(Colors(colors))
    }

    /// A subtype, by the game's number for it, that a word read as when a text change on what made
    /// the token or copy had changed that word or another beside it (see CR 612.1): none for a
    /// creature type that no card of the game names.
    #[must_use]
    pub fn read_subtype(number: Option<u8>) -> Addition<C> {
        Addition {
            card: C::from_index(number.map_or(Self::NO_TYPE, usize::from)),
            entry: Addition::<C>::READ_SUBTYPE,
        }
    }

    /// The subtype it holds, if it is one ([`Addition::read_subtype`]).
    #[inline]
    pub fn subtype_read(self) -> Option<Option<u8>> {
        (self.entry == Addition::<C>::READ_SUBTYPE).then(|| {
            let number = u8::try_from(self.card.index()).ok();
            number.filter(|&n| usize::from(n) != Self::NO_TYPE)
        })
    }

    /// The words that the abilities of a token are read through, where a text change on its creator
    /// changed one they name: "a token with “This token can’t block non-Spirit creatures”" is
    /// text of the creator (see CR 612.1). `words` is the number of the set that the state keeps
    /// ([`crate::State::capture_ability_words`]).
    #[must_use]
    pub fn read_words(words: u8) -> Addition<C> {
        Addition {
            card: C::from_index(usize::from(words)),
            entry: Addition::<C>::READ_WORDS,
        }
    }

    /// The number of the set of words it holds, if it is one ([`Addition::read_words`]).
    #[inline]
    pub fn words_read(self) -> Option<u8> {
        (self.entry == Addition::<C>::READ_WORDS)
            .then(|| u8::try_from(self.card.index()).ok())
            .flatten()
    }

    /// Whether it holds what a token's creator defined ([`Addition::defined`],
    /// [`Addition::chosen`]) or what a word read as ([`Addition::read_colors`],
    /// [`Addition::read_subtype`], [`Addition::read_words`]), and so names no card.
    #[inline]
    pub fn names_no_card(self) -> bool {
        self.defined_value().is_some()
            || self.chosen_qualities().is_some()
            || self.colors_read().is_some()
            || self.subtype_read().is_some()
            || self.words_read().is_some()
    }

    /// The bit of [`Addition::entry`] for `face`.
    fn back(face: FaceIx) -> u8 {
        match face {
            FaceIx::FRONT => 0,
            FaceIx::BACK => Addition::<C>::BACK,
            _ => panic!("an addition of a face neither front nor back"),
        }
    }

    /// Whether it is every ability of its face ([`Addition::every_ability`]) rather than a
    /// copy exception.
    #[inline]
    pub fn is_every_ability(self) -> bool {
        self.entry & !Addition::<C>::BACK == Addition::<C>::EVERY
    }

    /// The card at whose face the exception is listed. A defined number
    /// ([`Addition::defined`]) names no card.
    #[inline]
    pub fn card(self) -> C {
        self.card
    }

    /// The face that lists it.
    #[inline]
    pub fn face(self) -> FaceIx {
        if self.entry & Addition::<C>::BACK == 0 {
            FaceIx::FRONT
        } else {
            FaceIx::BACK
        }
    }

    /// Its index in that face's [`vellum_card::Face::excepts`]: none for every ability of the
    /// face ([`Addition::every_ability`]), for epic taken away, for what a token's creator
    /// defined and for what a word read as.
    #[inline]
    pub fn except(self) -> Option<ExceptIx> {
        let index = self.entry & !Addition::<C>::BACK;
        (index < Addition::<C>::EXCEPTIONS).then(|| ExceptIx::new(index))
    }

    /// The changes it makes as an exception, in the order they apply: none for every ability
    /// of a face, which changes no value but the abilities, or for a defined number.
    #[inline]
    pub fn changes(self, t: &GameTable) -> &'static [CopyChange] {
        match self.except() {
            Some(except) => t.def(self.card).face(self.face()).excepts[except.index()].0,
            None => &[],
        }
    }

    /// Whether a layout whose card index is `D` can hold this addition.
    pub(crate) fn fits<D: CardId>(self) -> Result<(), crate::fit::Misfit> {
        if let Some((stat, value)) = self.defined_value() {
            let max = Addition::<D>::BIAS;
            let min = -max;
            if !(min..=max).contains(&value) {
                return Err(crate::fit::Misfit::ValueOutOfRange {
                    quantity: match stat {
                        DefinedStat::Power => "defined power",
                        DefinedStat::Toughness => "defined toughness",
                    },
                    value,
                    min,
                    max,
                });
            }
        }
        Ok(())
    }

    /// The addition with its card numbered by another layout.
    #[inline]
    pub(crate) fn relayout<D: CardId>(self) -> Addition<D> {
        if let Some((stat, value)) = self.defined_value() {
            return Addition::defined(stat, value).expect("a defined stat past the layout's range");
        }
        Addition {
            card: crate::relayout::card(self.card),
            entry: self.entry,
        }
    }
}

/// Which of a token's two numbers an [`Addition::defined`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DefinedStat {
    Power,
    Toughness,
}

/// The additions copiable values hold in a layout ([`crate::Layout::Additions`]): a fixed
/// array, filled from the start, so that [`crate::query::Copiable`] stays `Copy` in every
/// layout. [`Small`](crate::Small) holds three, which is room for a copy of a copy of a copy
/// that each made with an exception, as when a creature enters as a copy of one that entered
/// as a copy of another such copy; a fourth is [`Full`] and stalls the game into
/// [`Large`](crate::Large).
pub trait AdditionList<C: CardId>:
    Copy
    + Debug
    + Default
    + Eq
    + Hash
    + Send
    + Sync
    + AsRef<[Option<Addition<C>>]>
    + AsMut<[Option<Addition<C>>]>
{
    /// The list with no addition.
    const NONE: Self;

    /// Whether it holds none: an exact copy, or no copy at all.
    #[inline]
    fn is_empty(&self) -> bool {
        self.as_ref().first().is_none_or(Option::is_none)
    }

    /// The additions in the order they were made.
    #[inline]
    fn iter(&self) -> impl Iterator<Item = Addition<C>> + '_ {
        self.as_ref().iter().map_while(|&addition| addition)
    }

    /// Adds `addition` after the others. [`Full`] if the list has no room for it.
    #[inline]
    fn push(&mut self, addition: Addition<C>) -> Result<(), Full> {
        let free = self
            .as_mut()
            .iter_mut()
            .find(|a| a.is_none())
            .ok_or(Full::here())?;
        *free = Some(addition);
        Ok(())
    }

    /// How many it holds.
    #[inline]
    fn len(&self) -> usize {
        self.iter().count()
    }
}

impl<C: CardId, const N: usize> AdditionList<C> for [Option<Addition<C>>; N]
where
    [Option<Addition<C>>; N]: Default,
{
    const NONE: Self = [None; N];
}
