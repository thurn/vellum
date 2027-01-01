//! What a permanent's badges say: the plaque's power and toughness, loyalty or defense, inked against
//! the printed numbers, and the count of each kind of counter, as pieces of shaped text.

use vellum_protocol::protocol::{
    CardType, Counter, EvidenceView, MarkedAbility, ObjectView, ZoneName,
};

use crate::faces::ListedFace;
use kit_base::tokens::{badge, color};

/// Glyphs the badge atlas shapes. Digits are indexed by their value, followed by signs,
/// the letters used for Roman numerals, and the compact quantity suffixes.
pub const GLYPHS: [&str; 25] = [
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "+", "-", "/", "×", "I", "V", "X", "L", "C",
    ".", "K", "M", "B", "T", "Q",
];
const PLUS: usize = 10;
const MINUS: usize = 11;
const SLASH: usize = 12;
const TIMES: usize = 13;
const ROMAN: usize = 14;
const DOT: usize = 19;
const SUFFIX_K: usize = 20;
const SUFFIX_M: usize = 21;
const SUFFIX_B: usize = 22;
const SUFFIX_T: usize = 23;
const SUFFIX_Q: usize = 24;

/// A compact signed 64-bit power and toughness pair takes at most 15 pieces (`-18446Q/-18446Q`).
/// A Roman numeral through 255 uses at most nine.
const LONGEST: usize = 24;

/// Values below this threshold are formatted as exact integers; values at or above it use
/// compact `K`/`M`/`B`/`T`/`Q` suffixes.
const COMPACT_THRESHOLD: u64 = 10_000;

/// Compact representation of a non-negative 64-bit integer: an integer part, an optional single
/// decimal digit (for values `1.0`–`9.9` of a unit with a non-zero tenth), and an optional suffix
/// glyph index (`SUFFIX_K`..=`SUFFIX_Q`).
struct CompactParts {
    whole: u64,
    tenths: Option<u8>,
    suffix: Option<usize>,
}

fn compact_parts(value: u64) -> CompactParts {
    const UNITS: [(u64, usize); 5] = [
        (1_000_000_000_000_000, SUFFIX_Q),
        (1_000_000_000_000, SUFFIX_T),
        (1_000_000_000, SUFFIX_B),
        (1_000_000, SUFFIX_M),
        (1_000, SUFFIX_K),
    ];
    if value < COMPACT_THRESHOLD {
        return CompactParts {
            whole: value,
            tenths: None,
            suffix: None,
        };
    }
    for (unit, suffix) in UNITS {
        if value >= unit {
            let whole = value / unit;
            let tenths = if whole < 10 {
                let digit = ((value % unit) / (unit / 10)) as u8;
                (digit > 0).then_some(digit)
            } else {
                None
            };
            return CompactParts {
                whole,
                tenths,
                suffix: Some(suffix),
            };
        }
    }
    unreachable!("value >= COMPACT_THRESHOLD is always >= 1_000")
}

/// Formats an unsigned 64-bit quantity compactly: exact integers below `10_000`, then `10K`,
/// `1.2M`, `3.4B`, `5.6T`, `9.2Q`.
#[must_use]
pub fn compact_unsigned(value: u64) -> String {
    let parts = compact_parts(value);
    let mut out = parts.whole.to_string();
    if let Some(tenths) = parts.tenths {
        out.push('.');
        out.push(char::from(b'0' + tenths));
    }
    if let Some(suffix) = parts.suffix {
        out.push_str(GLYPHS[suffix]);
    }
    out
}

/// Formats a signed 64-bit quantity compactly, with a leading `-` when negative.
#[must_use]
pub fn compact_signed(value: i64) -> String {
    let body = compact_unsigned(value.unsigned_abs());
    if value < 0 { format!("-{body}") } else { body }
}

/// The evidence badge of a flat card face: "23/6".
#[must_use]
pub fn evidence_text(EvidenceView { total, need }: EvidenceView) -> String {
    format!("{}/{need}", compact_unsigned(total))
}

/// How a number reads against the one printed on the card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Printed,
    Up,
    Down,
}

impl Tone {
    fn of(now: i64, printed: Option<i32>) -> Self {
        match printed.map(|printed| now.cmp(&i64::from(printed))) {
            Some(std::cmp::Ordering::Greater) => Self::Up,
            Some(std::cmp::Ordering::Less) => Self::Down,
            _ => Self::Printed,
        }
    }

    /// The ink of a number on the pale plaque (`.card-pt b` and `toneClass`).
    fn ink(self) -> [u8; 4] {
        match self {
            Self::Printed => badge::PLAQUE_INK,
            Self::Up => color::STAT_UP_INK,
            Self::Down => color::STAT_DOWN_INK,
        }
    }
}

/// One glyph piece of a badge's label, with its ink and whether it belongs to a raised or
/// lowered number.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Piece {
    pub glyph: usize,
    pub ink: [u8; 4],
    pub tone: Tone,
}

/// A badge's text: up to `LONGEST` pieces, each with its ink and tone.
#[derive(Clone, Copy)]
pub struct Label {
    pieces: [Piece; LONGEST],
    len: usize,
}

impl Default for Label {
    fn default() -> Self {
        Self {
            pieces: [Piece::default(); LONGEST],
            len: 0,
        }
    }
}

impl Label {
    /// The size of a pile of identical cards or a batched stack entry, preceded by a
    /// multiplication sign.
    #[must_use]
    pub fn copies(value: u64) -> Self {
        let mut label = Self::default();
        label.push(TIMES, badge::COUNT_INK);
        label.unsigned_with_tone(value, badge::COUNT_INK, Tone::Printed);
        label
    }

    /// The count in the gold badge at the lower left of a permanent.
    #[must_use]
    pub fn devotion(count: u64) -> Self {
        let mut label = Self::default();
        label.unsigned_with_tone(count, badge::PLAQUE_INK, Tone::Printed);
        label
    }

    /// A number beside a gold icon: the unused exhaust abilities of a permanent with two or
    /// more, or the size of a party.
    #[must_use]
    pub fn gold(count: u64) -> Self {
        let mut label = Self::default();
        label.unsigned_with_tone(count, color::GOLD, Tone::Printed);
        label
    }

    /// The total mana value a player could collect as evidence, then the number a card needs.
    #[must_use]
    pub fn evidence(EvidenceView { total, need }: EvidenceView) -> Self {
        let mut label = Self::default();
        label.unsigned_with_tone(total, color::TYPE, Tone::Printed);
        label.push(SLASH, color::TYPE);
        label.unsigned_with_tone(u64::from(need), color::TYPE, Tone::Printed);
        label
    }

    /// The creature cards that an undergrowth ability counts.
    #[must_use]
    pub fn undergrowth(count: u32) -> Self {
        let mut label = Self::default();
        label.unsigned_with_tone(u64::from(count), color::TYPE, Tone::Printed);
        label
    }

    /// A number lit up on an Attraction.
    #[must_use]
    pub fn light(number: u8) -> Self {
        let mut label = Self::default();
        label.unsigned_with_tone(number.into(), badge::COUNT_INK, Tone::Printed);
        label
    }

    /// The charge counters on the plate of a permanent with a station symbol.
    #[must_use]
    pub fn station(count: u64) -> Self {
        let mut label = Self::default();
        label.unsigned_with_tone(count, badge::COUNT_INK, Tone::Printed);
        label
    }

    /// A Roman numeral assembled from the badge atlas's letter glyphs.
    #[must_use]
    pub fn roman(mut chapter: u8, ink: [u8; 4]) -> Self {
        let mut label = Self::default();
        // Glyph indices at ROMAN, in order: I, V, X, L, C.
        for (value, glyphs) in [
            (100, &[4][..]),
            (90, &[2, 4][..]),
            (50, &[3][..]),
            (40, &[2, 3][..]),
            (10, &[2][..]),
            (9, &[0, 2][..]),
            (5, &[1][..]),
            (4, &[0, 1][..]),
            (1, &[0][..]),
        ] {
            while chapter >= value {
                chapter -= value;
                for glyph in glyphs {
                    label.push(ROMAN + glyph, ink);
                }
            }
        }
        label
    }

    fn push(&mut self, piece: usize, ink: [u8; 4]) {
        self.push_toned(piece, ink, Tone::Printed);
    }

    fn push_toned(&mut self, glyph: usize, ink: [u8; 4], tone: Tone) {
        if self.len < LONGEST {
            self.pieces[self.len] = Piece { glyph, ink, tone };
            self.len += 1;
        }
    }

    /// The count on a counter's disc, after its sign when `signed` and the counter has one: with
    /// Colourblind indicators on, a +1/+1 counter's disc reads `+2` and a -1/-1 counter's `-2`,
    /// because their green and red inks alone do not tell them apart.
    #[must_use]
    pub fn counter(disc: Disc, signed: bool) -> Self {
        let mut label = Self::default();
        match disc.sign {
            Some(Sign::Plus) if signed => label.push(PLUS, disc.ink),
            Some(Sign::Minus) if signed => label.push(MINUS, disc.ink),
            _ => {}
        }
        label.number(disc.count, disc.ink);
        label
    }

    /// `value` as pieces, with a minus sign when it is below zero.
    pub fn number(&mut self, value: i64, ink: [u8; 4]) {
        self.number_with_tone(value, ink, Tone::Printed);
    }

    fn number_with_tone(&mut self, value: i64, ink: [u8; 4], tone: Tone) {
        if value < 0 {
            self.push_toned(MINUS, ink, tone);
        }
        self.unsigned_with_tone(value.unsigned_abs(), ink, tone);
    }

    fn unsigned_with_tone(&mut self, value: u64, ink: [u8; 4], tone: Tone) {
        let parts = compact_parts(value);
        let mut magnitude = parts.whole;
        let mut digits = [0_usize; 20];
        let mut count = 0;
        loop {
            digits[count] = (magnitude % 10) as usize;
            count += 1;
            magnitude /= 10;
            if magnitude == 0 {
                break;
            }
        }
        for &digit in digits[..count].iter().rev() {
            self.push_toned(digit, ink, tone);
        }
        if let Some(tenths) = parts.tenths {
            self.push_toned(DOT, ink, tone);
            self.push_toned(usize::from(tenths), ink, tone);
        }
        if let Some(suffix) = parts.suffix {
            self.push_toned(suffix, ink, tone);
        }
    }

    /// Glyph indices in display order, each with its ink and tone.
    #[must_use]
    pub fn pieces(&self) -> &[Piece] {
        &self.pieces[..self.len]
    }

    /// Number of contiguous raised or lowered runs in this label.
    #[must_use]
    pub fn tone_bar_count(&self) -> usize {
        let mut count = 0;
        let mut prev = Tone::Printed;
        for piece in self.pieces() {
            if piece.tone != Tone::Printed && piece.tone != prev {
                count += 1;
            }
            prev = piece.tone;
        }
        count
    }
}

/// An asterisk is blue even when the other number is printed. Damage still takes precedence.
fn stat(now: i64, printed: Option<i32>, text: Option<&str>) -> ([u8; 4], Tone) {
    if text.is_some_and(|s| s.contains('*')) {
        return (color::STAT_DEFINED_INK, Tone::Printed);
    }
    let tone = Tone::of(now, printed.or_else(|| text?.parse().ok()));
    (tone.ink(), tone)
}

/// The plaque's label and fill: power and toughness for a creature, loyalty for a
/// planeswalker, defense for a battle, or none. A Vehicle that is not a creature shows the power
/// and toughness its card prints in grey, so that a player can see whether it is crewed. A
/// Spacecraft below its station threshold shows none in Arena (`lD1ugQMKlDo` 1:04:15.2).
#[must_use]
pub fn plaque(object: &ObjectView, face: Option<&ListedFace>) -> Option<(Label, [u8; 4])> {
    let fill = match face.map_or(&[][..], |face| face.colors.as_slice()) {
        [] => badge::PLAQUE_COLORLESS,
        [only] => match only.as_str() {
            "W" => badge::PLAQUE_WHITE,
            "U" => badge::PLAQUE_BLUE,
            "B" => badge::PLAQUE_BLACK,
            "R" => badge::PLAQUE_RED,
            "G" => badge::PLAQUE_GREEN,
            _ => badge::PLAQUE_COLORLESS,
        },
        _ => badge::PLAQUE_GOLD,
    };
    let mut label = Label::default();
    if let Some(pt) = object.pt {
        // A copy that sets its own stats also replaces any printed asterisks.
        let face = face.filter(|_| object.copy_pt.is_none());
        let printed = object
            .copy_pt
            .map(|pt| pt.map(i32::from))
            .or_else(|| face.and_then(|face| face.printed));
        let (power_ink, power) = stat(
            pt.power,
            printed.map(|[n, _]| n),
            face.and_then(|f| f.text.power.as_deref()),
        );
        let (toughness_ink, toughness) = if object.damage > 0 {
            (Tone::Down.ink(), Tone::Down)
        } else {
            stat(
                pt.toughness,
                printed.map(|[_, n]| n),
                face.and_then(|f| f.text.toughness.as_deref()),
            )
        };
        label.number_with_tone(pt.power, power_ink, power);
        label.push(SLASH, badge::PLAQUE_INK);
        label.number_with_tone(
            pt.toughness.saturating_sub(object.damage).max(0),
            toughness_ink,
            toughness,
        );
        return Some((label, fill));
    }
    let Some(kind) = plaque_counter(object) else {
        return idle_vehicle(object, face?).map(|label| (label, fill));
    };
    let count = object
        .counters
        .iter()
        .find(|counter| counter.kind == kind)
        .map_or(0, |counter| counter.count);
    label.number(count, badge::PLAQUE_INK);
    Some((label, fill))
}

/// The power and toughness printed on the Vehicle `object`, in grey, while it is a permanent
/// that is not a creature. The view sends power and toughness only for a creature.
fn idle_vehicle(object: &ObjectView, face: &ListedFace) -> Option<Label> {
    let [power, toughness] = face.printed?;
    let vehicle = (face.text.type_line)
        .split(|c: char| !c.is_alphanumeric())
        .any(|word| word == "Vehicle");
    if !vehicle || object.zone != ZoneName::Battlefield {
        return None;
    }
    let mut label = Label::default();
    label.number(power.into(), badge::PLAQUE_IDLE_INK);
    label.push(SLASH, badge::PLAQUE_IDLE_INK);
    label.number(toughness.into(), badge::PLAQUE_IDLE_INK);
    Some(label)
}

/// The counter a plaque without power and toughness counts: a planeswalker's loyalty, or a
/// battle's defense, which MTG Arena draws in the same place on a badge of its own
/// (`2VW6ZzmS8U4` 24:21.0, 33:47.0). A battle keeps its badge at 0 defense, while its
/// defeat trigger waits, and a planeswalker on the battlefield keeps its badge at 0 loyalty,
/// where Sanctum Lurker lets it stay.
fn plaque_counter(object: &ObjectView) -> Option<Counter> {
    let planeswalker =
        object.zone == ZoneName::Battlefield && object.types.contains(&CardType::Planeswalker);
    if planeswalker || object.counters.iter().any(|c| c.kind == Counter::Loyalty) {
        Some(Counter::Loyalty)
    } else {
        object.is_battle().then_some(Counter::Defense)
    }
}

/// Which way a counter moves power and toughness.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sign {
    Plus,
    Minus,
}

/// One counter disc: its count, the ink of its number, and the sign a +1/+1 or -1/-1 counter
/// carries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Disc {
    pub count: i64,
    pub ink: [u8; 4],
    pub sign: Option<Sign>,
    /// The icon the disc carries beside its count, for the kinds that have one.
    pub mark: Option<Mark>,
}

/// An icon a counter's disc carries beside its count.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Stun,
    Shield,
    /// The icon of the keyword that a keyword counter grants, as on the tile of an ability a
    /// permanent gained.
    Keyword(MarkedAbility),
}

impl Mark {
    /// The mark on the disc of a counter of `kind`, or None for a kind with no icon.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "an ordinary counter from the generated catalog has no icon"
    )]
    const fn of(kind: Counter) -> Option<Self> {
        Some(match kind {
            Counter::Stun => Self::Stun,
            Counter::Shield => Self::Shield,
            Counter::Deathtouch => Self::Keyword(MarkedAbility::Deathtouch),
            Counter::DoubleStrike => Self::Keyword(MarkedAbility::DoubleStrike),
            Counter::FirstStrike => Self::Keyword(MarkedAbility::FirstStrike),
            Counter::Flying => Self::Keyword(MarkedAbility::Flying),
            Counter::Haste => Self::Keyword(MarkedAbility::Haste),
            Counter::Hexproof
            | Counter::HexproofFromActivatedAndTriggeredAbilities
            | Counter::HexproofFromBlack
            | Counter::HexproofFromBlue
            | Counter::HexproofFromGreen
            | Counter::HexproofFromInstants
            | Counter::HexproofFromMonocolored
            | Counter::HexproofFromMulticolored
            | Counter::HexproofFromPlaneswalkers
            | Counter::HexproofFromRed
            | Counter::HexproofFromWhite => Self::Keyword(MarkedAbility::Hexproof),
            Counter::Indestructible => Self::Keyword(MarkedAbility::Indestructible),
            Counter::Lifelink => Self::Keyword(MarkedAbility::Lifelink),
            Counter::Menace => Self::Keyword(MarkedAbility::Menace),
            Counter::Reach => Self::Keyword(MarkedAbility::Reach),
            Counter::Trample => Self::Keyword(MarkedAbility::Trample),
            Counter::Vigilance => Self::Keyword(MarkedAbility::Vigilance),
            _ => return None,
        })
    }
}

/// The count of each kind of counter on `object` but the loyalty or defense its plaque shows, and the
/// color its number is drawn in: the bright stat colors for +1/+1 and -1/-1 counters, and the
/// disc's pale ink for every other kind. Named counters have a row of their own.
///
/// A planeswalker that is also a creature, as Kaito, Bane of Nightmares is on his controller's
/// turn, has power and toughness on its plaque, so its loyalty comes first among the discs: MTG
/// Arena keeps his loyalty shield at the card's upper right edge, below the name bar, while
/// his 3/4 stands at the lower right (`0VsYGs88NXA` 31:16).
pub fn counters(object: &ObjectView) -> impl Iterator<Item = Disc> + '_ {
    // The counter the plaque would count, which goes on a disc of its own, first, when power
    // and toughness take the plaque.
    let plaqued = plaque_counter(object);
    let on_disc = object.pt.is_some();
    let loyalty = object
        .counters
        .iter()
        .filter(move |counter| on_disc && counter.count != 0 && Some(counter.kind) == plaqued);
    let others = object
        .counters
        .iter()
        .filter(move |counter| Some(counter.kind) != plaqued && counter.count != 0)
        // The station plate counts these.
        .filter(|counter| counter.kind != Counter::Charge || object.station.is_none());
    // A Saga's lore count comes first, so that a Saga that is a creature, whose power and
    // toughness shorten the column, never loses it to its other counters.
    let first = move |kind: Counter| object.saga_chapters.is_some() && kind == Counter::Lore;
    let lore = others.clone().filter(move |counter| first(counter.kind));
    let others = others.filter(move |counter| !first(counter.kind));
    loyalty.chain(lore).chain(others).map(|counter| {
        let (ink, sign) = match counter.kind {
            Counter::PlusOne => (color::STAT_UP, Some(Sign::Plus)),
            Counter::MinusOne => (color::STAT_DOWN, Some(Sign::Minus)),
            _ => (badge::COUNTER_DISC_INK, None),
        };
        Disc {
            count: counter.count,
            ink,
            sign,
            mark: Mark::of(counter.kind),
        }
    })
}

#[cfg(test)]
mod tests {
    use super::{GLYPHS, Label, compact_signed, compact_unsigned};

    #[test]
    fn compact_formats_thresholds_and_suffixes() {
        assert_eq!(compact_unsigned(0), "0");
        assert_eq!(compact_unsigned(9_999), "9999");
        assert_eq!(compact_unsigned(10_000), "10K");
        assert_eq!(compact_unsigned(123_456), "123K");
        assert_eq!(compact_unsigned(1_000_000), "1M");
        assert_eq!(compact_unsigned(1_200_000), "1.2M");
        assert_eq!(compact_unsigned(3_400_000_000), "3.4B");
        assert_eq!(compact_unsigned(5_600_000_000_000), "5.6T");
        assert_eq!(compact_unsigned(9_200_000_000_000_000), "9.2Q");
        assert_eq!(compact_unsigned(u64::MAX), "18446Q");
        assert_eq!(compact_signed(-10_000), "-10K");
        assert_eq!(compact_signed(-9_999), "-9999");
        assert_eq!(compact_signed(i64::MIN), "-9223Q");

        let rendered: String = Label::copies(1_000_000)
            .pieces()
            .iter()
            .map(|piece| GLYPHS[piece.glyph])
            .collect();
        assert_eq!(rendered, "×1M");
    }
}
