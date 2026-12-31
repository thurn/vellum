//! What a player can bring to a game beside their cards: an Attraction deck
//! ([CR 718](https://yawgatog.com/resources/magic-rules/#R718)) and sticker sheets
//! ([CR 123](https://yawgatog.com/resources/magic-rules/#R123)).
//!
//! These are identifiers and printed data only. `data/supplements.json` lists what each
//! identifier names.

use crate::ability::Ability;
use crate::definition::{CardDef, Face, Shape, card_with_shape};

/// One sticker sheet, by its insert number in the `sunf` set: 1 to [`SheetId::COUNT`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SheetId(u8);

impl SheetId {
    /// How many sheets are printed.
    pub const COUNT: u8 = 48;

    /// The sheet with insert number `number`, if there is one.
    pub const fn try_new(number: u8) -> Option<SheetId> {
        if number >= 1 && number <= SheetId::COUNT {
            Some(SheetId(number))
        } else {
            None
        }
    }

    /// The sheet with insert number `number`.
    ///
    /// # Panics
    ///
    /// If `number` is not 1 to [`SheetId::COUNT`].
    pub const fn new(number: u8) -> SheetId {
        match SheetId::try_new(number) {
            Some(id) => id,
            None => panic!("a sticker sheet is numbered 1 to 48"),
        }
    }

    pub const fn number(self) -> u8 {
        self.0
    }

    /// How many stickers a sheet has: three names, three pictures, two abilities, and two powers
    /// and toughnesses, whose slots are in that order.
    pub const SLOTS: u8 = 10;

    /// The slot of the first ability sticker. The second is next.
    pub const FIRST_ABILITY: u8 = 6;

    /// The sticker in `slot`, from 0 to [`SheetId::SLOTS`] less one. The abilities of an ability
    /// sticker are empty here: a [`SheetEntry`] has them.
    pub const fn sticker(self, slot: u8) -> StickerDef {
        STICKERS[self.0 as usize - 1][slot as usize]
    }
}

impl SheetId {
    /// The English rules text printed on the ability sticker in `slot`, without reminder text, or
    /// `None` for a sticker of another kind.
    pub fn ability_text(self, slot: u8) -> Option<&'static str> {
        let place = usize::from(slot.checked_sub(SheetId::FIRST_ABILITY)?);
        STICKER_TEXTS[usize::from(self.0 - 1)].get(place).copied()
    }
}

// `STICKERS`, every sheet's slots in insert order, and `STICKER_TEXTS`, which the build script
// writes from `data/supplements.json`.
include!(concat!(env!("OUT_DIR"), "/stickers.rs"));

/// One printing of an Attraction: its row, from 0, in the `attractions` list of
/// `data/supplements.json`. The printing decides which numbers are lit
/// ([CR 718.1](https://yawgatog.com/resources/magic-rules/#R7181)), so a name is not enough.
///
/// The row can move when the catalog changes, so whatever is saved or sent names the printing by
/// its set and collector number instead.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct AttractionPrint(pub u16);

/// The numbers lit up on an Attraction ([CR 718.1]): "Each Attraction ... has a column of circled
/// numbers on the right side of its text box. Numbers in white text on a brightly colored
/// background are said to be “lit up” on those cards."
///
/// [CR 718.1]: https://yawgatog.com/resources/magic-rules/#R7181
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Lights(u8);

impl Lights {
    /// No number: what every other card has.
    pub const NONE: Lights = Lights(0);

    /// The lights of a mask whose bit `n - 1` is the number `n`, as `data/supplements.json`
    /// writes them.
    ///
    /// # Panics
    ///
    /// If the mask has a bit for a number above 6.
    pub const fn from_mask(mask: u8) -> Lights {
        assert!(mask < 1 << 6, "a light is a number from 1 to 6");
        Lights(mask)
    }

    /// Bit `n - 1` for each lit number `n`.
    pub const fn mask(self) -> u8 {
        self.0
    }

    /// Whether `number` is lit up.
    pub const fn has(self, number: u8) -> bool {
        number >= 1 && number <= 6 && self.0 & (1 << (number - 1)) != 0
    }

    /// Whether no number is lit up.
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// What `data/supplements.json` says of one printing of an Attraction ([`AttractionPrint`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AttractionCard {
    pub name: &'static str,
    /// The set code and collector number, which name the printing in a save or a message.
    pub set: &'static str,
    pub number: &'static str,
    pub lights: Lights,
}

/// The supplements one player brings, borrowed from whoever validated them. Neither list is part
/// of the player's deck. An empty list means the player brings none.
///
/// A constructed list is what the player registered. A limited list may repeat a sheet, and each
/// entry is its own physical sheet. The order is the submitted order: a fixture that fixes the
/// order of the Attraction deck lists its top card first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Supplement<'a> {
    pub attractions: &'a [AttractionPrint],
    pub sheets: &'a [SheetId],
}

impl Supplement<'_> {
    pub const NONE: Supplement<'static> = Supplement {
        attractions: &[],
        sheets: &[],
    };

    pub const fn is_empty(&self) -> bool {
        self.attractions.is_empty() && self.sheets.is_empty()
    }
}

/// What one sticker shows, whatever object it is on
/// ([CR 123.1](https://yawgatog.com/resources/magic-rules/#R1231)).
#[derive(Clone, Copy, Debug)]
pub enum StickerFace {
    /// A word of a name.
    Name(&'static str),
    /// A picture, by its place among the sheet's art slots. No rule reads what it shows.
    Art(u8),
    /// Rules text.
    Ability(&'static [Ability]),
    /// Printed power and toughness.
    PowerToughness(i16, i16),
}

impl StickerFace {
    /// Which of the four kinds of sticker it is.
    pub const fn kind(&self) -> StickerKind {
        match self {
            StickerFace::Name(_) => StickerKind::Name,
            StickerFace::Art(_) => StickerKind::Art,
            StickerFace::Ability(_) => StickerKind::Ability,
            StickerFace::PowerToughness(..) => StickerKind::PowerToughness,
        }
    }
}

/// One of the four kinds of sticker ([CR 123.1]): "There are four kinds of stickers: name
/// stickers; ability stickers; power and toughness stickers; and art stickers."
///
/// [CR 123.1]: https://yawgatog.com/resources/magic-rules/#R1231
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum StickerKind {
    Name,
    Art,
    Ability,
    PowerToughness,
}

impl StickerKind {
    /// Every kind, in the order a sheet prints them.
    pub const ALL: [StickerKind; 4] = [
        StickerKind::Name,
        StickerKind::Art,
        StickerKind::Ability,
        StickerKind::PowerToughness,
    ];
}

/// One physical sticker of its owner's: which of the sheets they play with, from 0 in the order
/// they got them, and which slot of that sheet ([`SheetId::sticker`]). The owner is the owner of
/// the object it is on, since a player puts stickers only on objects they own
/// ([CR 123.3b](https://yawgatog.com/resources/magic-rules/#R1233b)). Two copies of one insert are
/// two sheets, so their stickers differ
/// ([CR 123.3a](https://yawgatog.com/resources/magic-rules/#R1233a)).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct StickerId {
    pub sheet: u8,
    pub slot: u8,
}

/// What an effect counts on name stickers ([`crate::Amount::NameStickers`]). A letter is the same in
/// either case (see CR 123.6d), and spaces and punctuation are no letters.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NameMetric {
    /// "Each unique vowel" ([CR 123.6e]): "These count the number of different vowels that appear on
    /// that sticker, even if one or more of them appear more than once. The vowels are A, E, I,
    /// O, U, and Y."
    ///
    /// [CR 123.6e]: https://yawgatog.com/resources/magic-rules/#R1236e
    UniqueVowels,
    /// "The number of u's": every place where this capital letter is printed.
    Letter(u8),
    /// The stickers that begin with the letter chosen before
    /// ([`crate::ChoiceEffect::ChooseLetter`]).
    BeginsChosen,
    /// The stickers with at least so many letters.
    AtLeast(u8),
    /// The stickers with at most so many letters.
    AtMost(u8),
    /// The stickers.
    Count,
}

impl NameMetric {
    /// What one sticker that says `words` adds to the count, where `chosen` is the capital letter
    /// chosen before, if any.
    pub fn of(self, words: &str, chosen: Option<u8>) -> usize {
        let letters = || {
            (words.bytes())
                .filter(u8::is_ascii_alphabetic)
                .map(|letter| letter.to_ascii_uppercase())
        };
        match self {
            NameMetric::UniqueVowels => (b"AEIOUY".iter())
                .filter(|&&vowel| letters().any(|letter| letter == vowel))
                .count(),
            NameMetric::Letter(counted) => letters().filter(|&letter| letter == counted).count(),
            NameMetric::BeginsChosen => usize::from(chosen.is_some() && letters().next() == chosen),
            NameMetric::AtLeast(least) => usize::from(letters().count() >= usize::from(least)),
            NameMetric::AtMost(most) => usize::from(letters().count() <= usize::from(most)),
            NameMetric::Count => 1,
        }
    }
}

/// Which stickers an instruction to place some allows ([`crate::ChoiceEffect::PlaceSticker`]).
#[derive(Clone, Copy, Debug)]
pub struct StickerSpec {
    /// The kind it must be. None accepts any kind.
    pub kind: Option<StickerKind>,
    /// How many may be placed, one after another, each on an object chosen for it: "distribute up
    /// to two art stickers among one or two nonland permanents you own".
    pub limit: u8,
    /// "With ticket cost X or less ... without paying that sticker's ticket cost": free up to the
    /// evaluated ticket cap, which excludes stickers of a higher cost. None pays each cost.
    pub free_up_to: Option<&'static crate::Amount>,
}

impl StickerSpec {
    /// "A sticker", of any kind, for its ticket cost.
    pub const ANY: StickerSpec = StickerSpec {
        kind: None,
        limit: 1,
        free_up_to: None,
    };

    /// "A name sticker", "an art sticker" and so on, for its ticket cost.
    pub const fn of(kind: StickerKind) -> StickerSpec {
        StickerSpec {
            kind: Some(kind),
            ..StickerSpec::ANY
        }
    }
}

/// One slot of a sticker sheet.
#[derive(Clone, Copy, Debug)]
pub struct StickerDef {
    /// The ticket counters it costs to put on an object. Zero for a free sticker.
    pub tickets: u8,
    pub face: StickerFace,
}

/// The rules text of one sheet's two ability stickers, in printed order. Each sheet has a file of
/// its own that writes one, so sheets are added independently.
///
/// Each ability is written as one that another object is granted ([`Face::grants`]): "this" is the
/// object that has the ability, and a keyword is a static ability that gives it to
/// [`crate::Objects::This`].
#[derive(Clone, Copy, Debug)]
pub struct SheetEntry {
    pub abilities: [&'static [Ability]; 2],
    /// The tokens that the abilities create, each listed once.
    pub tokens: &'static [&'static CardDef],
}

impl SheetEntry {
    /// The entry of a sheet whose first ability sticker prints `first` and whose second prints
    /// `second`.
    pub const fn new(first: &'static [Ability], second: &'static [Ability]) -> SheetEntry {
        SheetEntry {
            abilities: [first, second],
            tokens: &[],
        }
    }

    /// The entry, with the tokens its abilities create.
    #[must_use]
    pub const fn creating(self, tokens: &'static [&'static CardDef]) -> SheetEntry {
        SheetEntry { tokens, ..self }
    }

    /// How many abilities its two stickers print.
    pub const fn count(&self) -> usize {
        self.abilities[0].len() + self.abilities[1].len()
    }

    /// The abilities of both stickers, in printed order: `N` is [`SheetEntry::count`].
    ///
    /// # Panics
    ///
    /// If `N` is another number, or a sticker prints no ability.
    pub const fn printed<const N: usize>(&self) -> [Ability; N] {
        let [first, second] = self.abilities;
        assert!(N == self.count(), "the number of the sheet's abilities");
        assert!(
            !first.is_empty() && !second.is_empty(),
            "an ability sticker prints an ability"
        );
        let mut printed = [first[0]; N];
        let mut i = 0;
        while i < N {
            printed[i] = if i < first.len() {
                first[i]
            } else {
                second[i - first.len()]
            };
            i += 1;
        }
        printed
    }

    /// The definition that a game with the sheet has among its cards, whose one face, `face`, grants
    /// [`SheetEntry::printed`], so that everything a game works out from its cards' abilities covers
    /// the sheet's too. It is no card: nothing puts it in a zone, and a sticker sheet has no
    /// characteristics ([CR 123.2](https://yawgatog.com/resources/magic-rules/#R1232)).
    pub const fn card(&self, face: &'static [Face; 1]) -> CardDef {
        card_with_shape("Sticker Sheet", Shape::Inherent, face).creating(self.tokens)
    }
}

/// A sheet's rules text as a game's card table has it.
#[derive(Clone, Copy, Debug)]
pub struct SheetCard {
    pub entry: &'static SheetEntry,
    /// [`SheetEntry::card`].
    pub card: &'static CardDef,
}

/// The [`SheetCard`] of the [`SheetEntry`] in the static `$entry`, in statics of its own.
#[macro_export]
macro_rules! sheet_card {
    ($entry:path) => {{
        static PRINTED: [$crate::Ability; $entry.count()] = $entry.printed();
        static FACE: [$crate::Face; 1] = [$crate::Face::EMPTY.grants(&PRINTED)];
        static CARD: $crate::CardDef = $entry.card(&FACE);
        $crate::SheetCard {
            entry: &$entry,
            card: &CARD,
        }
    }};
}

#[cfg(test)]
mod tests {
    use super::{NameMetric, SheetId, StickerFace, StickerId};
    use crate::Purpose;

    #[test]
    fn letters_count_in_either_case_and_punctuation_does_not() {
        let of = |metric: NameMetric, words| metric.of(words, Some(b'P'));
        assert_eq!(of(NameMetric::UniqueVowels, "Yawgmoth Yay"), 3);
        assert_eq!(of(NameMetric::UniqueVowels, "Hmm"), 0);
        assert_eq!(of(NameMetric::Letter(b'U'), "Unassuming"), 2);
        assert_eq!(of(NameMetric::BeginsChosen, "'Pea-Brained"), 1);
        assert_eq!(of(NameMetric::BeginsChosen, "Dinosaur"), 0);
        assert_eq!(NameMetric::BeginsChosen.of("Pea-Brained", None), 0);
        assert_eq!(of(NameMetric::AtLeast(10), "Pea-Brained"), 1);
        assert_eq!(of(NameMetric::AtLeast(11), "Pea-Brained"), 0);
        assert_eq!(of(NameMetric::AtMost(6), "Hot Dog"), 1);
        assert_eq!(of(NameMetric::Count, "Hot Dog"), 1);
    }

    /// One sheet as its insert prints it: the number, three names, the costs of the two ability
    /// stickers, and each power and toughness sticker's cost and size.
    type Insert = (u8, [&'static str; 3], [u8; 2], [(u8, i16, i16); 2]);

    #[rustfmt::skip]
    const INSERTS: [Insert; 8] = [
        (17, ["Goblin", "Coward", "Parade"], [2, 3], [(2, 2, 3), (4, 8, 4)]),
        (18, ["Phyrexian", "Midway", "Bamboozle"], [2, 3], [(2, 4, 2), (5, 6, 9)]),
        (19, ["Eternal", "Acrobat", "Toast"], [2, 3], [(3, 4, 4), (5, 7, 8)]),
        (20, ["Jetpack", "Death", "Seltzer"], [2, 3], [(3, 2, 7), (4, 6, 5)]),
        (21, ["Demonic", "Tourist", "Laser"], [2, 3], [(2, 1, 4), (5, 9, 6)]),
        (22, ["Cursed", "Firebreathing", "Yogurt"], [2, 5], [(2, 4, 2), (4, 4, 8)]),
        (23, ["Ancestral", "Hot Dog", "Minotaur"], [2, 3], [(2, 1, 4), (5, 8, 6)]),
        (24, ["Familiar", "Beeble", "Mascot"], [2, 4], [(2, 2, 3), (3, 5, 3)]),
    ];

    #[test]
    fn sheets_17_to_24_have_the_inserts_slots_and_costs() {
        for (number, names, abilities, sizes) in INSERTS {
            let sheet = SheetId::new(number);
            let found: [(u8, StickerFace); 10] = std::array::from_fn(|slot| {
                let id = StickerId {
                    sheet: 2,
                    slot: u8::try_from(slot).unwrap(),
                };
                let option = Purpose::sticker_option(id);
                assert_eq!(Purpose::sticker_of_option(option), Some(id));
                let sticker = sheet.sticker(id.slot);
                (sticker.tickets, sticker.face)
            });
            let [first, second] = abilities;
            let [small, large] =
                sizes.map(|(cost, p, t)| (cost, StickerFace::PowerToughness(p, t)));
            let [a, b, c] = names.map(|name| (0, StickerFace::Name(name)));
            let art = |place| (0, StickerFace::Art(place));
            let ability = |cost| (cost, StickerFace::Ability(&[]));
            let printed = [
                a,
                b,
                c,
                art(0),
                art(1),
                art(2),
                ability(first),
                ability(second),
                small,
                large,
            ];
            assert_eq!(
                format!("{found:?}"),
                format!("{printed:?}"),
                "sheet {number}"
            );
        }
    }
}
