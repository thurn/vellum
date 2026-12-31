//! What a player can bring to a game beside their cards: an Attraction deck
//! ([CR 718](https://yawgatog.com/resources/magic-rules/#R718)) and sticker sheets
//! ([CR 123](https://yawgatog.com/resources/magic-rules/#R123)).
//!
//! These are identifiers and printed data only. `data/supplements.json` lists what each
//! identifier names.

use crate::ability::Ability;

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

    /// The sticker in `slot`, from 0 to [`SheetId::SLOTS`] less one. The abilities of an ability
    /// sticker are empty here: a [`SheetEntry`] has them.
    pub const fn sticker(self, slot: u8) -> StickerDef {
        STICKERS[self.0 as usize - 1][slot as usize]
    }
}

// `STICKERS`, every sheet's slots in insert order, which the build script writes from
// `data/supplements.json`.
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

/// Which stickers an instruction to place some allows ([`crate::ChoiceEffect::PlaceSticker`]).
#[derive(Clone, Copy, Debug)]
pub struct StickerSpec {
    /// The kind it must be. None accepts any kind.
    pub kind: Option<StickerKind>,
    /// How many may be placed, one after another.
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
#[derive(Clone, Copy, Debug)]
pub struct SheetEntry {
    pub abilities: [&'static [Ability]; 2],
}
