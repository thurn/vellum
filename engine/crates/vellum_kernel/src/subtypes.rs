//! The subtypes of a game, numbered by its table, and the set of them a permanent has.
//!
//! Implements: CR 205.3c, CR 205.3e, CR 205.3j, CR 205.3m, CR 702.73a
//!
//! see [CR 205.3](https://yawgatog.com/resources/magic-rules/#R2053): the catalogs list over 500
//! subtypes (`vellum_card::Subtype`), too many for a bit each in every permanent's layer
//! results. A game can only ever meet the few its cards print, ask about or give, so the
//! [`crate::GameTable`] numbers those ([`SubtypeNumbers`]), as it numbers the game's cards,
//! and the state keeps a 128-bit [`GameSubtypes`] by those numbers. A game whose cards name
//! more than [`GAME_SUBTYPES`] fails to make a table
//! ([`crate::table::TableError::Subtypes`]).
//!
//! One bit stands for every creature type: what a changeling has
//! ([CR 702.73a](https://yawgatog.com/resources/magic-rules/#R70273a)): "Changeling is a
//! characteristic-defining ability. “Changeling” means “This object is every creature
//! type.”" A set with it contains every creature type, numbered by the game or not, and a
//! face that prints every creature type gets it in place of a number for each.
//!
//! An effect that lets a player choose a creature type
//! ([CR 205.3e](https://yawgatog.com/resources/magic-rules/#R2053e): "If an effect instructs
//! a player to choose a subtype, that player must choose one, and only one, existing
//! subtype") can choose one no card of the game names. Every such type has the same
//! consequences in the game, since nothing of it reads one, so the choice is among the
//! creature types the game numbers and one more for all the rest
//! ([`SubtypeNumbers::creature_types`]): the set stays 128 bits. One bit stands for all the rest in
//! the set of an object that was given such a type, so that it counts as a creature type the object
//! has, though no test for a named type finds it. A choice of a planeswalker type is made likewise ([`SubtypeNumbers::planeswalker_types`]).

use vellum_card::{CardDef, Subtype, Subtypes, Types, Words};

/// The subtypes a game numbers at most: a bit of [`GameSubtypes`] each, plus one bit for
/// a creature type no card of the game names, one for every nonbasic land type and one for every
/// creature type.
pub const GAME_SUBTYPES: usize = 125;

/// The bit of a creature type that no card of the game names (see CR 205.3m).
const UNNAMED_CREATURE_TYPE: usize = 125;

/// The bit of every nonbasic land type (see [CR 205.3i]).
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
const EVERY_NONBASIC_LAND_TYPE: usize = 126;

/// The bit of every creature type.
const EVERY_CREATURE_TYPE: usize = 127;

/// Whether `subtype` is a nonbasic land type (see [CR 205.3i]): a land subtype other than the five
/// basic land types (Forest, Island, Mountain, Plains, Swamp).
///
/// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
#[inline]
pub const fn is_nonbasic_land_type(subtype: Subtype) -> bool {
    (subtype.card_type().0 & Types::LAND.0) != 0
        && !matches!(
            subtype,
            Subtype::Plains
                | Subtype::Island
                | Subtype::Swamp
                | Subtype::Mountain
                | Subtype::Forest
        )
}

/// No number: a subtype the game's cards never name.
const UNNUMBERED: u8 = u8::MAX;

/// The card types whose subtypes are the creature types (CR 205.3m).
pub(crate) const CREATURE_TYPES: Types = Types::CREATURE.union(Types::KINDRED);

/// Every creature type, found as the crate compiles.
const EVERY: Subtypes = Subtypes::every(CREATURE_TYPES);

/// The numbers a game gives the subtypes its cards name.
#[derive(Clone, Debug)]
pub struct SubtypeNumbers {
    /// Per [`Subtype`], its number, or [`UNNUMBERED`].
    numbers: Vec<u8>,
    /// Per [`Subtype`], the test of whether a set has it, found once per game: the filters
    /// that ask for a subtype run in the scans over every permanent.
    tests: Vec<HasSubtype>,
    /// Per number, its subtype.
    subtypes: Vec<Subtype>,
    /// Each card type's subtypes, including the every-creature-type bit where applicable.
    by_type: [GameSubtypes; u16::BITS as usize],
    /// The subtypes some card of the game can give an object other than by printing them
    /// (`CardDef::given_subtypes`).
    given: GameSubtypes,
}

impl SubtypeNumbers {
    /// Numbers every subtype `defs` print, ask about or give (`CardDef::subtypes`), in
    /// [`Subtype`]'s order, so the same cards always number them alike. A face printing
    /// every creature type takes the bit of every creature type for them.
    ///
    /// # Errors
    ///
    /// How many there are, when that is more than [`GAME_SUBTYPES`].
    pub fn new(defs: &[&CardDef]) -> Result<Self, usize> {
        let mut named = Subtypes::NONE;
        let mut given = Subtypes::NONE;
        for def in defs {
            def.given_subtypes(&mut |subtypes| given = given.union(subtypes));
            def.subtypes(&mut |subtypes| {
                let subtypes = if subtypes.contains_all(EVERY) {
                    subtypes.minus(EVERY)
                } else {
                    subtypes
                };
                named = named.union(subtypes);
            });
        }
        let subtypes: Vec<Subtype> = named.iter().collect();
        if subtypes.len() > GAME_SUBTYPES {
            return Err(subtypes.len());
        }
        let mut numbers = vec![UNNUMBERED; Subtype::ALL.len()];
        let mut by_type = [GameSubtypes::NONE; u16::BITS as usize];
        for &(ty, _) in Types::NAMED {
            let index = ty.0.trailing_zeros() as usize;
            if ty.intersects(CREATURE_TYPES) {
                by_type[index] =
                    (by_type[index].with_bit(EVERY_CREATURE_TYPE)).with_bit(UNNAMED_CREATURE_TYPE);
            }
            if ty.intersects(Types::LAND) {
                by_type[index] = by_type[index].with_bit(EVERY_NONBASIC_LAND_TYPE);
            }
        }
        for (n, &subtype) in subtypes.iter().enumerate() {
            numbers[subtype.index()] = u8::try_from(n).expect("at most 125 numbers");
            for &(ty, _) in Types::NAMED {
                if ty.intersects(subtype.card_type()) {
                    let index = ty.0.trailing_zeros() as usize;
                    by_type[index] = by_type[index].with_bit(n);
                }
            }
        }
        let tests = Subtype::ALL
            .iter()
            .map(|&subtype| {
                let mask = GameSubtypes::NONE;
                let mask = match numbers[subtype.index()] {
                    UNNUMBERED => mask,
                    n => mask.with_bit(usize::from(n)),
                };
                let mask = if subtype.card_type().intersects(CREATURE_TYPES) {
                    mask.with_bit(EVERY_CREATURE_TYPE)
                } else {
                    mask
                };
                HasSubtype(if is_nonbasic_land_type(subtype) {
                    mask.with_bit(EVERY_NONBASIC_LAND_TYPE)
                } else {
                    mask
                })
            })
            .collect();
        let mut numbered = Self {
            numbers,
            tests,
            subtypes,
            by_type,
            given: GameSubtypes::NONE,
        };
        numbered.given = numbered.of(given);
        Ok(numbered)
    }

    /// Numbers each of `types` that has no number yet, after those the cards number, so no
    /// number the game's cards have changes. An object can be given one, so it counts among
    /// [`SubtypeNumbers::given`].
    ///
    /// # Errors
    ///
    /// How many there are, when that is more than [`GAME_SUBTYPES`].
    pub(crate) fn number_also(&mut self, types: &[Subtype]) -> Result<(), usize> {
        for &subtype in types {
            if self.numbers[subtype.index()] != UNNUMBERED {
                continue;
            }
            let n = self.subtypes.len();
            if n >= GAME_SUBTYPES {
                return Err(n + 1);
            }
            self.numbers[subtype.index()] = u8::try_from(n).expect("at most 125 numbers");
            self.subtypes.push(subtype);
            for &(ty, _) in Types::NAMED {
                if ty.intersects(subtype.card_type()) {
                    let index = ty.0.trailing_zeros() as usize;
                    self.by_type[index] = self.by_type[index].with_bit(n);
                }
            }
            self.tests[subtype.index()].0 = self.tests[subtype.index()].0.with_bit(n);
            self.given = self.given.with_bit(n);
        }
        Ok(())
    }

    /// The subtypes some card of the game can give an object other than by printing them: by
    /// a continuous effect or a copy exception. An object whose printed face lacks a subtype
    /// outside this set never has that subtype.
    #[inline]
    pub fn given(&self) -> GameSubtypes {
        self.given
    }

    /// The number of `subtype` in the game, if its cards name it.
    #[inline]
    fn number(&self, subtype: Subtype) -> Option<usize> {
        let n = self.numbers[subtype.index()];
        (n != UNNUMBERED).then_some(usize::from(n))
    }

    /// The number of `subtype` as an addition to copiable values keeps it, if the game's cards name
    /// it ([`crate::additions::Addition::read_subtype`]).
    pub(crate) fn number_of(&self, subtype: Subtype) -> Option<u8> {
        self.number(subtype).and_then(|n| u8::try_from(n).ok())
    }

    /// The subtype numbered `n`, if the game numbers one so.
    #[inline]
    pub fn subtype(&self, n: u8) -> Option<Subtype> {
        self.subtypes.get(usize::from(n)).copied()
    }

    /// A creature type that no card of the game names, other than Wall: what "another creature
    /// type" stands for once it has to be one ([`crate::chosen::ANOTHER`]).
    pub fn unnamed_creature_type(&self) -> Option<Subtype> {
        (Subtype::ALL.iter().copied()).find(|&subtype| {
            subtype.card_type().intersects(CREATURE_TYPES)
                && subtype != Subtype::Wall
                && self.number(subtype).is_none()
        })
    }

    /// The creature types the game numbers, each with its number, in number order
    /// ([CR 205.3m](https://yawgatog.com/resources/magic-rules/#R2053m)): "Creatures and
    /// kindreds share their lists of subtypes; these subtypes are called creature types."
    pub fn creature_types(&self) -> impl Iterator<Item = (u8, Subtype)> + '_ {
        self.numbered(CREATURE_TYPES)
    }

    /// The planeswalker types the game numbers, each with its number, in number order
    /// ([CR 205.3j]): "Planeswalkers have their own unique set of subtypes; these subtypes are
    /// called planeswalker types."
    ///
    /// [CR 205.3j]: https://yawgatog.com/resources/magic-rules/#R2053j
    pub fn planeswalker_types(&self) -> impl Iterator<Item = (u8, Subtype)> + '_ {
        self.numbered(Types::PLANESWALKER)
    }

    /// The subtypes of the card types `types` the game numbers, each with its number, in number
    /// order.
    pub(crate) fn numbered(&self, types: Types) -> impl Iterator<Item = (u8, Subtype)> + '_ {
        (0u8..)
            .zip(&self.subtypes)
            .filter(move |(_, subtype)| subtype.card_type().intersects(types))
            .map(|(n, &subtype)| (n, subtype))
    }

    /// The printed subtypes of the first two faces of each of `defs`, by these numbers: their
    /// type lines as printed ([`Words::NONE`]), the base an object without text changes
    /// starts from.
    pub fn of_cards(&self, defs: &[&CardDef]) -> Vec<[GameSubtypes; 2]> {
        defs.iter()
            .map(|d| {
                let of = |i: usize| {
                    d.faces.get(i).map_or(GameSubtypes::NONE, |f| {
                        self.of(f.subtypes.read(&Words::NONE))
                    })
                };
                [of(0), of(1)]
            })
            .collect()
    }

    /// The bit that `subtype` takes in a set: its number's, or for a creature type no card of the
    /// game names the one that stands for all of those. None for any other subtype without a number.
    fn bit(&self, subtype: Subtype) -> Option<usize> {
        self.number(subtype).or_else(|| {
            (subtype.card_type().intersects(CREATURE_TYPES)).then_some(UNNAMED_CREATURE_TYPE)
        })
    }

    /// The test of whether a set has `subtype`: one AND, to ask of many sets.
    #[inline]
    pub fn has(&self, subtype: Subtype) -> HasSubtype {
        self.tests[subtype.index()]
    }

    /// A face's printed subtypes by the game's numbers. Every one is numbered, but those of
    /// a face printing every creature type, which take the one bit, and a creature type that a text
    /// change put on the face and no card of the game names.
    pub fn of(&self, subtypes: Subtypes) -> GameSubtypes {
        let mut set = GameSubtypes::NONE;
        let subtypes = if subtypes.contains_all(EVERY) {
            set = set.with_bit(EVERY_CREATURE_TYPE);
            subtypes.minus(EVERY)
        } else {
            subtypes
        };
        for subtype in subtypes.iter() {
            if let Some(bit) = self.bit(subtype) {
                set = set.with_bit(bit);
            }
        }
        set
    }
}

/// A set of subtypes by a game's numbers ([`SubtypeNumbers`]), with a bit for every creature
/// type (CR 702.73a). Its members are read through the game's table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GameSubtypes([u64; 2]);

impl GameSubtypes {
    pub const NONE: GameSubtypes = GameSubtypes([0; 2]);

    #[inline]
    fn has_bit(self, bit: usize) -> bool {
        self.0[bit >> 6] & (1 << (bit & 63)) != 0
    }

    #[inline]
    fn with_bit(mut self, bit: usize) -> GameSubtypes {
        self.0[bit >> 6] |= 1 << (bit & 63);
        self
    }

    /// Whether the set has `subtype`, numbered by `numbers`. A subtype the game's cards never
    /// name is in no set, but a creature type in one with every creature type.
    #[inline]
    pub fn contains(self, numbers: &SubtypeNumbers, subtype: Subtype) -> bool {
        numbers.has(subtype).of(self)
    }

    /// Whether the set has the creature type the game numbered `n`, or every creature type.
    /// [`crate::chosen::ANOTHER`], a creature type no card of the game names, is in a set
    /// only with every creature type: two objects given such a type
    /// ([`GameSubtypes::unnamed_creature_type`]) may have different ones.
    #[inline]
    pub fn has_creature_type(self, n: u8) -> bool {
        self.has_bit(EVERY_CREATURE_TYPE)
            || (usize::from(n) < GAME_SUBTYPES && self.has_bit(usize::from(n)))
    }

    /// Whether the set has the subtype the game numbered `n`, which is no creature type: every
    /// creature type is not looked for ([`GameSubtypes::has_creature_type`] does).
    #[inline]
    pub fn has_numbered(self, n: u8) -> bool {
        usize::from(n) < GAME_SUBTYPES && self.has_bit(usize::from(n))
    }

    /// Whether the set has every creature type, as a changeling's does (see CR 702.73a).
    #[inline]
    pub fn every_creature_type(self) -> bool {
        self.has_bit(EVERY_CREATURE_TYPE)
    }

    /// Whether the set has a creature type that no card of the game names, given by an effect, apart
    /// from every creature type (see CR 205.3m).
    #[inline]
    pub fn unnamed_creature_type(self) -> bool {
        self.has_bit(UNNAMED_CREATURE_TYPE)
    }

    /// Whether the set has every nonbasic land type (see CR 205.3i).
    #[inline]
    pub fn every_nonbasic_land_type(self) -> bool {
        self.has_bit(EVERY_NONBASIC_LAND_TYPE)
    }

    /// Whether the set has a nonbasic land type (see CR 205.3i), one that the game numbers or
    /// every one there is.
    pub fn has_nonbasic_land_type(self, numbers: &SubtypeNumbers) -> bool {
        self.every_nonbasic_land_type() || self.iter(numbers).any(is_nonbasic_land_type)
    }

    /// The number of creature types in the set (see CR 205.3m): every one there is for an
    /// object that is every creature type ([CR 702.73a]): "'Changeling' means 'This object is
    /// every creature type.'"
    ///
    /// [CR 702.73a]: https://yawgatog.com/resources/magic-rules/#R70273a
    pub fn creature_type_count(self, numbers: &SubtypeNumbers) -> usize {
        if self.every_creature_type() {
            return (Subtype::ALL.iter())
                .filter(|subtype| subtype.card_type().intersects(CREATURE_TYPES))
                .count();
        }
        let of = self.of_types(numbers, CREATURE_TYPES);
        (of.0[0].count_ones() + of.0[1].count_ones()) as usize
    }

    /// Whether the set has at least `n` creature types
    /// ([`vellum_card::Filter::CreatureTypeCountAtLeast`]).
    pub fn has_creature_types(self, numbers: &SubtypeNumbers, n: u8) -> bool {
        self.every_creature_type() || self.creature_type_count(numbers) >= usize::from(n)
    }

    /// The number of subtypes in the set, of every card type
    /// (see [CR 205.3a](https://yawgatog.com/resources/magic-rules/#R2053a)): "A card can have one
    /// or more subtypes printed on its type line." One that is every creature type or every
    /// nonbasic land type counts each of them, numbered by the game or not, and a creature type
    /// that no card of the game names counts once.
    pub fn count(self, numbers: &SubtypeNumbers) -> usize {
        let every = |subtype: Subtype| {
            (self.every_creature_type() && subtype.card_type().intersects(CREATURE_TYPES))
                || (self.every_nonbasic_land_type() && is_nonbasic_land_type(subtype))
        };
        let listed = self.iter(numbers).filter(|&s| !every(s)).count();
        let unnamed = self.unnamed_creature_type() && !self.every_creature_type();
        listed + usize::from(unnamed) + Subtype::ALL.iter().filter(|&&s| every(s)).count()
    }

    /// The subtypes present in either set.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self([self.0[0] | other.0[0], self.0[1] | other.0[1]])
    }

    /// Whether the sets have a member in common, every creature type being one member.
    #[inline]
    pub const fn intersects(self, other: Self) -> bool {
        (self.0[0] & other.0[0]) | (self.0[1] & other.0[1]) != 0
    }

    /// The set with `subtype` added. A creature type no card of the game names, which only a
    /// player's choice gives, is added as the one member that stands for all of those.
    ///
    /// # Panics
    ///
    /// In a debug build, when the game's cards never name `subtype` and it is no creature type: `CardDef::subtypes`
    /// finds every subtype a definition's data gives, so only a Rust body could.
    #[inline]
    #[must_use]
    pub fn with(self, numbers: &SubtypeNumbers, subtype: Subtype) -> GameSubtypes {
        let Some(bit) = numbers.bit(subtype) else {
            debug_assert!(false, "no card of the game names the subtype {subtype:?}");
            return self;
        };
        self.with_bit(bit)
    }

    /// The set with the subtype the game numbered `n` added.
    #[inline]
    #[must_use]
    pub(crate) fn with_numbered(self, n: u8) -> GameSubtypes {
        debug_assert!(usize::from(n) < GAME_SUBTYPES, "a subtype's number");
        self.with_bit(usize::from(n))
    }

    /// The set without `subtype`, which is no creature type: every creature type is one member
    /// and can't lose one of them.
    #[must_use]
    pub fn without(self, numbers: &SubtypeNumbers, subtype: Subtype) -> GameSubtypes {
        let of = numbers
            .number(subtype)
            .map_or(GameSubtypes::NONE, |n| GameSubtypes::NONE.with_bit(n));
        GameSubtypes([self.0[0] & !of.0[0], self.0[1] & !of.0[1]])
    }

    /// The set with every creature type added (see
    /// [CR 702.73a](https://yawgatog.com/resources/magic-rules/#R70273a)): “Changeling”
    /// means “This object is every creature type.”
    #[inline]
    #[must_use]
    pub fn with_every_creature_type(self) -> GameSubtypes {
        self.with_bit(EVERY_CREATURE_TYPE)
    }

    /// The set, that of a type line, as it is once an exchange of text boxes took the changeling
    /// printed below it. A face that prints changeling keeps no word of its type line but its other
    /// card types' ([`SubtypeNumbers::of`]), and every such creature is a Shapeshifter, so it is one
    /// here where the game numbers that type. Any other set is as it was.
    #[must_use]
    pub fn without_printed_changeling(self, numbers: &SubtypeNumbers) -> GameSubtypes {
        if !self.every_creature_type() {
            return self;
        }
        let every = GameSubtypes::NONE.with_every_creature_type();
        let rest = GameSubtypes([self.0[0] & !every.0[0], self.0[1] & !every.0[1]]);
        (numbers.number(Subtype::Shapeshifter)).map_or(rest, |n| rest.with_bit(n))
    }

    /// The set with a creature type that no card of the game names added (see CR 205.3m), one member
    /// however many of them an object is given.
    #[inline]
    #[must_use]
    pub(crate) fn with_unnamed_creature_type(self) -> GameSubtypes {
        self.with_bit(UNNAMED_CREATURE_TYPE)
    }

    /// The set with every nonbasic land type added (see CR 205.3i).
    #[inline]
    #[must_use]
    pub fn with_every_nonbasic_land_type(self) -> GameSubtypes {
        self.with_bit(EVERY_NONBASIC_LAND_TYPE)
    }

    /// The members correlated with one of `types`, the card types they belong to
    /// ([CR 205.3c](https://yawgatog.com/resources/magic-rules/#R2053c)).
    #[must_use]
    pub fn of_types(self, numbers: &SubtypeNumbers, types: Types) -> GameSubtypes {
        let mut mask = GameSubtypes::NONE;
        let mut remaining = types.0;
        while remaining != 0 {
            mask = mask.union(numbers.by_type[remaining.trailing_zeros() as usize]);
            remaining &= remaining - 1;
        }
        GameSubtypes([self.0[0] & mask.0[0], self.0[1] & mask.0[1]])
    }

    /// The members correlated with none of `types`
    /// ([CR 205.3c](https://yawgatog.com/resources/magic-rules/#R2053c)): what is left when
    /// an effect sets a subtype of those card types.
    #[must_use]
    pub fn without_types(self, numbers: &SubtypeNumbers, types: Types) -> GameSubtypes {
        let of = self.of_types(numbers, types);
        GameSubtypes([self.0[0] & !of.0[0], self.0[1] & !of.0[1]])
    }

    /// The numbered members, in [`Subtype`]'s order; with every creature type, those the
    /// game numbers. A creature type no card of the game names is none of them.
    pub fn iter(self, numbers: &SubtypeNumbers) -> impl Iterator<Item = Subtype> + '_ {
        numbers
            .subtypes
            .iter()
            .copied()
            .filter(move |&subtype| self.contains(numbers, subtype))
    }
}

/// Whether a set has one subtype ([`SubtypeNumbers::has`]): the subtype's bit, and the bit of
/// every creature type for a creature type.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HasSubtype(GameSubtypes);

impl HasSubtype {
    /// Whether a set has either subtype, in one test.
    #[inline]
    #[must_use]
    pub fn or(self, other: HasSubtype) -> HasSubtype {
        HasSubtype(self.0.union(other.0))
    }

    /// Whether any set of the game can have the subtype: whether its cards name it, or it is
    /// a creature type.
    #[inline]
    pub fn possible(self) -> bool {
        self.0 != GameSubtypes::NONE
    }

    /// Whether `set` has the subtype.
    #[inline]
    pub fn of(self, set: GameSubtypes) -> bool {
        (set.0[0] & self.0.0[0]) | (set.0[1] & self.0.0[1]) != 0
    }
}

#[cfg(test)]
mod tests {
    use vellum_card::{CardDef, Face, Subtype, Subtypes, Types, card};

    use super::{GAME_SUBTYPES, GameSubtypes, SubtypeNumbers};

    static KNIGHT: CardDef = card(
        "Knight",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .subtypes(Subtypes::of(&[Subtype::Human, Subtype::Knight]))],
    );
    static SHAPESHIFTER: CardDef = card(
        "Shapeshifter",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .subtypes(Subtypes::every(Types::CREATURE))],
    );
    static LAND: CardDef = card(
        "Land",
        &[Face::EMPTY
            .types(Types::LAND)
            .subtypes(Subtypes::of(&[Subtype::Island]))],
    );

    /// A game numbers what its cards print, in order, and no other subtype is in a set.
    #[test]
    fn a_game_numbers_its_subtypes() {
        let numbers = SubtypeNumbers::new(&[&LAND, &KNIGHT]).unwrap();
        let knight = numbers.of(KNIGHT.faces[0].subtypes.read(&vellum_card::Words::NONE));
        assert!(knight.contains(&numbers, Subtype::Knight));
        assert!(!knight.contains(&numbers, Subtype::Island));
        assert!(!knight.contains(&numbers, Subtype::Elf));
        assert_eq!(
            knight.iter(&numbers).collect::<Vec<_>>(),
            vec![Subtype::Human, Subtype::Knight]
        );
        let land = numbers
            .of(LAND.faces[0].subtypes.read(&vellum_card::Words::NONE))
            .with(&numbers, Subtype::Knight);
        assert_eq!(
            land.iter(&numbers).collect::<Vec<_>>(),
            vec![Subtype::Island, Subtype::Knight]
        );
        assert!(numbers.has(Subtype::Knight).of(land) && !numbers.has(Subtype::Human).of(land));
    }

    static FORESTS: CardDef = card(
        "Forests",
        &[Face::EMPTY
            .types(Types::LAND)
            .abilities(&[vellum_card::Ability::static_ability(
                &vellum_card::LayerSpec {
                    affected: vellum_card::prelude::permanents(vellum_card::prelude::land()),
                    condition: None,
                    modifications: &[vellum_card::Modification::AddSubtype(Subtype::Forest)],
                },
            )])],
    );

    /// The subtypes a game's cards give by an effect are apart from those they only print:
    /// no object of this game can become an Island or a Knight, and any land a Forest.
    #[test]
    fn a_game_knows_the_subtypes_its_effects_give() {
        let numbers = SubtypeNumbers::new(&[&LAND, &KNIGHT, &FORESTS]).unwrap();
        let given = numbers.given();
        assert!(numbers.has(Subtype::Forest).of(given));
        assert!(!numbers.has(Subtype::Island).of(given));
        assert!(!numbers.has(Subtype::Knight).of(given));
        let printed = SubtypeNumbers::new(&[&LAND, &KNIGHT]).unwrap();
        assert_eq!(printed.given(), GameSubtypes::NONE);
    }

    /// CR 702.73a: a changeling is every creature type, though the game numbers none, and
    /// keeps them while it is a creature (CR 205.3c).
    #[test]
    fn a_changeling_is_every_creature_type() {
        let numbers = SubtypeNumbers::new(&[&SHAPESHIFTER, &LAND]).unwrap();
        let every = numbers.of(SHAPESHIFTER.faces[0]
            .subtypes
            .read(&vellum_card::Words::NONE));
        assert!(every.contains(&numbers, Subtype::Elf));
        assert!(every.contains(&numbers, Subtype::TimeLord));
        assert!(!every.contains(&numbers, Subtype::Island));
        assert_eq!(every.of_types(&numbers, Types::LAND), GameSubtypes::NONE);
        assert_eq!(every.of_types(&numbers, Types::KINDRED), every);
        // Counted, it is every creature type there is, numbered or not (CR 205.3m), beside
        // the subtypes of other card types.
        let creature_types = every.creature_type_count(&numbers);
        assert_eq!(every.count(&numbers), creature_types);
        let land = every.with(&numbers, Subtype::Island);
        assert_eq!(land.count(&numbers), creature_types + 1);
    }

    /// CR 205.3m: a creature type that no card of the game names is one more creature type of the
    /// object given it, which no test for a type finds and which another creature type replaces.
    #[test]
    fn an_unnamed_creature_type_counts_and_matches_nothing() {
        let numbers = SubtypeNumbers::new(&[&LAND, &KNIGHT]).unwrap();
        let unnamed = numbers.unnamed_creature_type().unwrap();
        let set = GameSubtypes::NONE
            .with(&numbers, Subtype::Island)
            .with(&numbers, unnamed);
        assert!(set.unnamed_creature_type());
        assert_eq!(set.creature_type_count(&numbers), 1);
        assert_eq!(set.count(&numbers), 2);
        for subtype in Subtype::ALL {
            let has = subtype == Subtype::Island;
            assert_eq!(set.contains(&numbers, subtype), has, "{subtype:?}");
        }
        assert!(!set.has_creature_type(crate::chosen::ANOTHER) && !set.every_creature_type());
        assert!(!set.has_nonbasic_land_type(&numbers));
        let without = set.without_types(&numbers, Types::CREATURE);
        assert_eq!(without.count(&numbers), 1);
        let every = set.with_every_creature_type();
        let changeling = GameSubtypes::NONE
            .with(&numbers, Subtype::Island)
            .with_every_creature_type();
        assert_eq!(every.count(&numbers), changeling.count(&numbers));
    }

    /// CR 205.3i: every nonbasic land type matches every land subtype except the five basic
    /// land types, and is cleared when land subtypes are removed.
    #[test]
    fn every_nonbasic_land_type_excludes_basics() {
        let numbers = SubtypeNumbers::new(&[&LAND, &KNIGHT]).unwrap();
        let every = GameSubtypes::NONE.with_every_nonbasic_land_type();
        assert!(every.every_nonbasic_land_type());
        assert!(every.contains(&numbers, Subtype::Gate));
        assert!(every.contains(&numbers, Subtype::PowerPlant));
        assert!(every.contains(&numbers, Subtype::Urzas));
        assert!(!every.contains(&numbers, Subtype::Island));
        assert!(!every.contains(&numbers, Subtype::Forest));
        assert!(!every.contains(&numbers, Subtype::Knight));
        assert_eq!(every.of_types(&numbers, Types::LAND), every);
        assert_eq!(
            every.without_types(&numbers, Types::LAND),
            GameSubtypes::NONE
        );
    }

    /// CR 205.3i: a Desert has a nonbasic land type, and so does a land with every one of them. A
    /// basic Island, a creature and a land with no subtypes have none.
    #[test]
    fn a_basic_land_type_is_no_nonbasic_one() {
        static DESERT: CardDef = card(
            "Test Desert",
            &[Face::EMPTY
                .types(Types::LAND)
                .subtypes(Subtypes::of(&[Subtype::Desert, Subtype::Island]))],
        );
        let numbers = SubtypeNumbers::new(&[&DESERT, &KNIGHT]).unwrap();
        let of = |subtypes: &[Subtype]| {
            numbers
                .of(Subtypes::of(subtypes))
                .has_nonbasic_land_type(&numbers)
        };
        assert!(of(&[Subtype::Desert]));
        assert!(of(&[Subtype::Island, Subtype::Desert]));
        assert!(!of(&[Subtype::Island]));
        assert!(!of(&[Subtype::Knight]));
        assert!(!of(&[]));
        let every = GameSubtypes::NONE.with_every_nonbasic_land_type();
        assert!(every.has_nonbasic_land_type(&numbers));
    }

    /// A game whose cards name more subtypes than a set holds makes no numbers.
    #[test]
    fn too_many_subtypes() {
        let many: Vec<Subtype> = Subtype::ALL
            .iter()
            .copied()
            .filter(|s| s.card_type().contains(Types::CREATURE))
            .take(GAME_SUBTYPES + 1)
            .collect();
        let face = Face::EMPTY
            .types(Types::CREATURE)
            .subtypes(Subtypes::of(&many));
        let faces: &'static [Face] = Box::leak(Box::new([face]));
        let def: &'static CardDef = Box::leak(Box::new(card("Many", faces)));
        assert_eq!(SubtypeNumbers::new(&[def]).err(), Some(GAME_SUBTYPES + 1));
    }
}
