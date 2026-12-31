//! The designations a permanent has, such as a Class's level, monstrous or suspected.

use serde::{Deserialize, Serialize};

use super::{ObjectView, Side};

/// One level bar of a Class ([`super::ObjectRecord::class_bars`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelBar {
    /// The level the bar's ability makes the Class, 2 or more.
    pub level: u8,
    /// Which paragraph says the bar: it is the `nth` paragraph, counting from zero, of the
    /// face's rules text that says an activated ability, as `StackItem::Ability` numbers them.
    pub nth: u8,
}

impl ObjectView {
    /// Current colors in white, blue, black, red and green bit order when a color
    /// effect changes a permanent or spell. Zero means it became colorless.
    #[must_use]
    pub fn changed_colors(&self) -> Option<u8> {
        self.designations.iter().find_map(|entry| match entry {
            DesignationView::ChangedColors { colors } => Some(*colors),
            _ => None,
        })
    }

    /// How many levels a Class has: its highest bar's level, or none for an object that shows
    /// no level bars.
    #[must_use]
    pub fn class_level_count(&self) -> Option<u8> {
        self.class_bars.iter().map(|bar| bar.level).max()
    }

    /// The visible level of a Class, including level 1.
    #[must_use]
    pub fn class_level(&self) -> Option<u8> {
        self.designations
            .iter()
            .find_map(|designation| match designation {
                DesignationView::Level { level } => Some(*level),
                _ => None,
            })
    }

    /// How many exhaust abilities of a permanent have not been activated, or none when every
    /// one has or it has none.
    #[must_use]
    pub fn exhausts_left(&self) -> Option<u8> {
        (self.designations.iter()).find_map(|designation| match designation {
            DesignationView::Exhaust { left } => Some(*left),
            _ => None,
        })
    }
}

/// Which printing of an Attraction an object shows, and its lights.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AttractionView {
    /// The set code and collector number of the printing, such as `unf` and `212a`.
    pub set: String,
    pub number: String,
    /// The numbers lit up on it ([CR 718.1](https://yawgatog.com/resources/magic-rules/#R7181)):
    /// bit `n - 1` for the number `n`, from 1 to 6.
    pub lights: u8,
}

impl AttractionView {
    /// Whether `number`, from 1 to 6, is lit up.
    #[must_use]
    pub const fn is_lit(&self, number: u8) -> bool {
        self.lights & (1 << (number - 1)) != 0
    }

    /// The numbers that are lit up, the lowest first.
    pub fn lit(&self) -> impl Iterator<Item = u8> + '_ {
        (1..=6).filter(|&number| self.is_lit(number))
    }
}

/// A designation a permanent has. A designation is not a characteristic, a counter or a
/// status, so nothing else in an [`ObjectView`] shows it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum DesignationView {
    /// A Class's level. A Class without a level designation is at level 1 ([CR 717.2d]): "it
    /// is treated as though its level is 1." Shown for every Class, level 1 included.
    ///
    /// [CR 717.2d]: https://yawgatog.com/resources/magic-rules/#R7172d
    Level { level: u8 },
    /// A Case that is solved ([CR 720.3b](https://yawgatog.com/resources/magic-rules/#R7203b)).
    Solved,
    /// A permanent with a "To solve" ability printed on it that is not solved yet
    /// ([CR 720.3a](https://yawgatog.com/resources/magic-rules/#R7203a)). Not a rules
    /// designation; Arena badges it (`VBLoMG5n7uQ` 21:12).
    Unsolved,
    /// A monstrous permanent ([CR 701.37b](https://yawgatog.com/resources/magic-rules/#R70137b)).
    Monstrous,
    /// A saddled Mount ([CR 702.171b](https://yawgatog.com/resources/magic-rules/#R702171b)); Arena badges it (`3sEoP_s4DQE` 54:08.0).
    Saddled,
    /// A land whose earthbend return waits for it to die or be exiled ([CR 701.66a](https://yawgatog.com/resources/magic-rules/#R70166a)),
    /// not a rules designation; Arena badges it (`IEXcjBn3BXk` 57:06.0).
    Earthbent,
    /// A permanent whose spell was cast at a time a sorcery couldn't have been cast, as though it
    /// had flash, and which is sacrificed at the next cleanup step
    /// ([CR 603.7](https://yawgatog.com/resources/magic-rules/#R6037)). Not a rules designation;
    /// only its inspector says it.
    SacrificedAtCleanup,
    /// A prepared creature ([CR 723.1](https://yawgatog.com/resources/magic-rules/#R7231)),
    /// whose controller may cast the copy of its prepare spell in exile.
    Prepared,
    /// A suspected permanent ([CR 701.60b](https://yawgatog.com/resources/magic-rules/#R70160b)).
    Suspected,
    /// A harnessed permanent ([CR 701.64b](https://yawgatog.com/resources/magic-rules/#R70164b)),
    /// which has its ∞ abilities.
    Harnessed,
    /// A permanent that is a commander ([CR 903.3](https://yawgatog.com/resources/magic-rules/#R9033)),
    /// or a merged or melded one with a commander among its cards.
    Commander,
    /// The creature is its controller's Ring-bearer ([CR 701.54e](https://yawgatog.com/resources/magic-rules/#R70154e)).
    RingBearer,
    /// A battle's protector ([CR 310.9](https://yawgatog.com/resources/magic-rules/#R3109)).
    Protector { side: Side },
    /// How many exhaust abilities of the permanent have not been activated
    /// ([CR 702.177a](https://yawgatog.com/resources/magic-rules/#R702177a)), 1 or more. Absent
    /// when none is left and for a permanent without one. Not a rules designation; Arena badges
    /// it (`4KQXE9AfCUs` 28:50).
    Exhaust { left: u8 },
    /// The sector a creature is assigned to
    /// ([CR 702.158b](https://yawgatog.com/resources/magic-rules/#R702158b)).
    Sector { sector: SectorView },
    /// The numbered pile of a public permanent while a player chooses one of two piles.
    PileChoice { first: bool },
    /// The creature is in the pile with this label of those its controller divided creatures into
    /// for this combat (see CR 700.3), one for each such division.
    InPile { side: PileSideView },
    /// The attacker can be blocked this combat only by creatures in a pile with this label, but for
    /// those with flying ([CR 509.1b](https://yawgatog.com/resources/magic-rules/#R5091b)), one
    /// for each effect that says so.
    BlockedFromPile { side: PileSideView },
    /// A public color change on a permanent or spell, or the color chosen for a commander in the
    /// command zone (see [`ObjectView::changed_colors`]).
    ChangedColors { colors: u8 },
    /// One sticker on an object in any public zone
    /// ([CR 123.4](https://yawgatog.com/resources/magic-rules/#R1234)), the earliest first: the
    /// insert number of its sheet and its slot there, from 0. A sheet has three names, three
    /// pictures, two abilities, and two powers and toughnesses, in that order.
    Sticker { sheet: u8, slot: u8 },
}

impl DesignationView {
    /// The English rules text of the sticker, if it is an ability sticker.
    pub fn sticker_text(self) -> Option<&'static str> {
        let DesignationView::Sticker { sheet, slot } = self else {
            return None;
        };
        vellum_card::SheetId::try_new(sheet)?.ability_text(slot)
    }

    /// What is printed on the sticker, if it is one.
    pub fn sticker(self) -> Option<vellum_card::StickerFace> {
        let DesignationView::Sticker { sheet, slot } = self else {
            return None;
        };
        let sheet = vellum_card::SheetId::try_new(sheet)?;
        (slot < vellum_card::SheetId::SLOTS).then(|| sheet.sticker(slot).face)
    }
}

/// The two labels of the piles that creatures are divided into for a combat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PileSideView {
    Left,
    Right,
}

/// The three sectors that space sculptor divides the battlefield into.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SectorView {
    Alpha,
    Beta,
    Gamma,
}
