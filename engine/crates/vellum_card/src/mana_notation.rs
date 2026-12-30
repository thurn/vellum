//! Scryfall's mana cost notation read into counts: what [`crate::mana`] builds a
//! [`crate::ManaCost`] from. It depends on nothing, so `vellum_card_build` includes this file to
//! know which printed costs the engine can hold, as `mana` reads them, with no second list of
//! symbols.

/// A cost's symbols counted: generic mana, the colored and colorless symbols in the order W,
/// U, B, R, G, C (a Phyrexian symbol among them, as a symbol of its color), the {X} symbols,
/// and the hybrid symbols.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Notation {
    pub generic: u8,
    pub symbols: [u8; 6],
    pub x: u8,
    /// The word `crate::Hybrid` holds. Its two top bits say what the thirty below count: 0 for
    /// two-color hybrid symbols, three bits a pair in the order of [`HYBRID_PAIRS`],
    /// [`PHYREXIAN_MODE`] for how many of the symbols are Phyrexian, with their color
    /// ([`PHYREXIAN_COLOR`]) where the symbols don't settle it, or with
    /// [`HYBRID_PHYREXIAN`] for the pair of the one hybrid Phyrexian symbol, or with [`SNOW`] for
    /// how many snow symbols there are, or with [`COLORLESS_HYBRID`] for how many of the symbols of
    /// each color are colorless hybrid ones, and [`MONOCOLORED_MODE`] for monocolored hybrid
    /// symbols, three bits a color in the order W, U, B, R, G.
    pub hybrid: u32,
}

/// The ten two-color hybrid pairs, each as a bit per color in the order W, U, B, R, G: the
/// allied pairs {W/U}, {U/B}, {B/R}, {R/G}, {G/W}, then the enemy pairs {W/B}, {U/R}, {B/G},
/// {R/W}, {G/U}. `crate::Hybrid::PAIRS` is this list.
pub const HYBRID_PAIRS: [u8; 10] = [
    0b00011, 0b00110, 0b01100, 0b11000, 0b10001, 0b00101, 0b01010, 0b10100, 0b01001, 0b10010,
];

/// The most hybrid symbols of one pair a cost holds: three bits of [`Notation::hybrid`].
const MOST_HYBRID: u32 = 7;

/// The most monocolored hybrid symbols of one color a cost holds.
pub const MOST_MONOCOLORED: u8 = 7;

/// Where the bits of [`Notation::hybrid`] begin that say what the others count.
pub const MODE_SHIFT: u32 = 30;
/// The word counts Phyrexian symbols.
pub const PHYREXIAN_MODE: u32 = 1;
/// Where the bits of [`PHYREXIAN_COLOR`] begin.
pub const PHYREXIAN_COLOR_SHIFT: u32 = 4;
/// Beside [`PHYREXIAN_MODE`] and a count, the color of the Phyrexian symbols, as one more than its
/// place in the order W, U, B, R, G, in a cost that has a colored symbol of another color, such as
/// {W}{U}{B/P}{R}{G}. It is 0 where they have the one color among the cost's symbols.
pub const PHYREXIAN_COLOR: u32 = 0b111 << PHYREXIAN_COLOR_SHIFT;
/// Beside [`PHYREXIAN_MODE`], that the cost's one Phyrexian symbol is a hybrid one, such as
/// {R/G/P}: the low four bits are then the place of its pair in [`HYBRID_PAIRS`].
pub const HYBRID_PHYREXIAN: u32 = 1 << 28;
/// Beside [`PHYREXIAN_MODE`], that the word counts {S} symbols and no Phyrexian ones: the low eight
/// bits are then how many.
pub const SNOW: u32 = 1 << 27;
/// Beside [`PHYREXIAN_MODE`], that the word counts colorless hybrid symbols, such as {C/W}, and no
/// Phyrexian ones: the low fifteen bits are then how many of the symbols of each color are such,
/// three bits a color in the order W, U, B, R, G.
pub const COLORLESS_HYBRID: u32 = 1 << 26;
/// The word counts monocolored hybrid symbols.
pub const MONOCOLORED_MODE: u32 = 2;

/// The most colorless hybrid symbols of one color a cost holds.
pub const MOST_COLORLESS_HYBRID: u8 = 7;

/// The most Phyrexian symbols a cost holds. No printed cost has more.
const MOST_PHYREXIAN: u32 = 3;

/// What [`read`] says of a symbol no cost holds.
const CANNOT_HOLD: &str = "a mana symbol a cost cannot hold";

/// The bit of a color letter in the order W, U, B, R, G, or none for any other byte.
const fn color_bit(byte: u8) -> Option<u8> {
    match byte {
        b'W' => Some(0b00001),
        b'U' => Some(0b00010),
        b'B' => Some(0b00100),
        b'R' => Some(0b01000),
        b'G' => Some(0b10000),
        _ => None,
    }
}

/// The place in [`HYBRID_PAIRS`] of the pair of `colors`, a bit per color.
const fn pair_of(colors: u8) -> Option<u32> {
    let mut pair = 0;
    while (pair as usize) < HYBRID_PAIRS.len() {
        if HYBRID_PAIRS[pair as usize] == colors {
            return Some(pair);
        }
        pair += 1;
    }
    None
}

/// Reads `notation`, such as `{1}{U}`: the symbols a cost can hold
/// ([CR 107.4](https://yawgatog.com/resources/magic-rules/#R1074)), the colored and
/// colorless symbols `{W}`, `{U}`, `{B}`, `{R}`, `{G}` and `{C}`, numerical symbols such as
/// `{3}`, the variable symbol `{X}`, the two-color hybrid symbols such as `{W/U}`, with
/// their halves in either order, the monocolored hybrid symbols such as `{2/W}`, the colorless
/// hybrid symbols such as `{C/W}` ([CR 107.4e](https://yawgatog.com/resources/magic-rules/#R1074e))
/// beside ordinary symbols of any color, and the Phyrexian symbols such as `{B/P}`
/// ([CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f)), up to three of one color in a
/// cost, beside ordinary symbols of any color, as in `{W}{U}{B/P}{R}{G}`, or one hybrid Phyrexian
/// symbol such as `{R/G/P}` beside symbols of any color, and the snow symbol `{S}`
/// ([CR 107.4h](https://yawgatog.com/resources/magic-rules/#R1074h)) beside those with no slash.
///
/// # Errors
///
/// What is wrong, on anything else: a snow symbol beside one with a slash,
/// colorless hybrid symbols beside hybrid symbols of another kind or Phyrexian ones,
/// Phyrexian symbols of two colors or beside hybrid symbols, a second hybrid Phyrexian symbol or one
/// beside a hybrid or Phyrexian symbol of another kind, and monocolored hybrid symbols beside
/// two-color or Phyrexian ones, which no printed cost has.
pub const fn read(notation: &str) -> Result<Notation, &'static str> {
    let bytes = notation.as_bytes();
    let mut read = Notation {
        generic: 0,
        symbols: [0; 6],
        x: 0,
        hybrid: 0,
    };
    let mut halved = Halved {
        pairs: 0,
        phyrexian: [0; 5],
        hybrid_phyrexian: None,
        monocolored: 0,
        colorless: [0; 5],
        snow: 0,
    };
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] != b'{' {
            return Err("a mana symbol opens with a brace");
        }
        i += 1;
        if i + 3 < bytes.len() && bytes[i + 1] == b'/' && bytes[i + 3] == b'}' {
            halved = match halved.with(bytes[i], bytes[i + 2]) {
                Ok(more) => more,
                Err(why) => return Err(why),
            };
            i += 4;
            continue;
        }
        if i + 5 < bytes.len()
            && bytes[i + 1] == b'/'
            && bytes[i + 3] == b'/'
            && bytes[i + 4] == b'P'
            && bytes[i + 5] == b'}'
        {
            halved = match halved.with_hybrid_phyrexian(bytes[i], bytes[i + 2]) {
                Ok(more) => more,
                Err(why) => return Err(why),
            };
            i += 6;
            continue;
        }
        let start = i;
        let mut number = 0u8;
        while i < bytes.len() && bytes[i].is_ascii_digit() {
            let Some(tens) = number.checked_mul(10) else {
                return Err("more generic mana than a cost holds");
            };
            let Some(value) = tens.checked_add(bytes[i] - b'0') else {
                return Err("more generic mana than a cost holds");
            };
            if read.generic.checked_add(value).is_none() {
                return Err("more generic mana than a cost holds");
            }
            number = value;
            i += 1;
        }
        if i > start {
            read.generic += number;
        } else {
            if i >= bytes.len() {
                return Err("a mana symbol was left open");
            }
            let index = match bytes[i] {
                b'W' => 0,
                b'U' => 1,
                b'B' => 2,
                b'R' => 3,
                b'G' => 4,
                b'C' => 5,
                b'X' => 6,
                b'S' => 7,
                _ => return Err(CANNOT_HOLD),
            };
            if index == 7 {
                halved.snow += 1;
            } else if index == 6 {
                read.x += 1;
            } else {
                read.symbols[index] += 1;
            }
            i += 1;
        }
        if i < bytes.len() && bytes[i] == b'/' {
            return Err(CANNOT_HOLD);
        }
        if i >= bytes.len() || bytes[i] != b'}' {
            return Err("a mana symbol closes with a brace");
        }
        i += 1;
    }
    halved.into_cost(read)
}

/// The symbols that [`Notation::hybrid`] counts, those written with a slash and {S}, as [`read`]
/// counts them.
#[derive(Clone, Copy)]
struct Halved {
    /// Two-color hybrid symbols, three bits for each of [`HYBRID_PAIRS`].
    pairs: u32,
    /// Phyrexian symbols by color, W, U, B, R, G.
    phyrexian: [u8; 5],
    /// The place in [`HYBRID_PAIRS`] of the pair of the hybrid Phyrexian symbol, if there is one.
    hybrid_phyrexian: Option<u32>,
    /// Monocolored hybrid symbols, three bits for each color, W, U, B, R, G.
    monocolored: u32,
    /// Colorless hybrid symbols by color, W, U, B, R, G.
    colorless: [u8; 5],
    /// Snow symbols.
    snow: u8,
}

impl Halved {
    /// These and the symbol whose halves are the bytes `a` and `b`.
    const fn with(self, a: u8, b: u8) -> Result<Halved, &'static str> {
        let mut more = self;
        if b == b'P' {
            let Some(color) = color_bit(a) else {
                return Err(CANNOT_HOLD);
            };
            more.phyrexian[color.trailing_zeros() as usize] += 1;
            return Ok(more);
        }
        let Some(second) = color_bit(b) else {
            return Err(CANNOT_HOLD);
        };
        if a == b'2' {
            let shift = 3 * second.trailing_zeros();
            if (self.monocolored >> shift) & 0b111 == MOST_MONOCOLORED as u32 {
                return Err("more hybrid symbols of one color than a cost holds");
            }
            more.monocolored += 1 << shift;
            return Ok(more);
        }
        if a == b'C' {
            let color = second.trailing_zeros() as usize;
            if self.colorless[color] == MOST_COLORLESS_HYBRID {
                return Err("more hybrid symbols of one color than a cost holds");
            }
            more.colorless[color] += 1;
            return Ok(more);
        }
        let Some(first) = color_bit(a) else {
            return Err(CANNOT_HOLD);
        };
        let Some(pair) = pair_of(first | second) else {
            return Err(CANNOT_HOLD);
        };
        let shift = 3 * pair;
        if (self.pairs >> shift) & 0b111 == MOST_HYBRID {
            return Err("more hybrid symbols of one pair than a cost holds");
        }
        more.pairs += 1 << shift;
        Ok(more)
    }

    /// These and the hybrid Phyrexian symbol whose colors are the bytes `a` and `b`.
    const fn with_hybrid_phyrexian(self, a: u8, b: u8) -> Result<Halved, &'static str> {
        let (Some(first), Some(second)) = (color_bit(a), color_bit(b)) else {
            return Err(CANNOT_HOLD);
        };
        let Some(pair) = pair_of(first | second) else {
            return Err(CANNOT_HOLD);
        };
        if self.hybrid_phyrexian.is_some() {
            return Err("more hybrid Phyrexian symbols than a cost holds");
        }
        let mut more = self;
        more.hybrid_phyrexian = Some(pair);
        Ok(more)
    }

    /// `read`, which has the cost's other symbols, with these.
    const fn into_cost(self, mut read: Notation) -> Result<Notation, &'static str> {
        let mut phyrexian = 0;
        // The color of the Phyrexian symbols, a place in the order W, U, B, R, G, and what
        // `PHYREXIAN_COLOR` says for it.
        let mut color = None;
        let mut named = 0;
        let mut c = 0;
        while c < 5 {
            named += 1 << PHYREXIAN_COLOR_SHIFT;
            if self.phyrexian[c] > 0 {
                if color.is_some() {
                    return Err("Phyrexian symbols of two colors");
                }
                color = Some((c, named));
            }
            read.symbols[c] += self.phyrexian[c];
            phyrexian += self.phyrexian[c] as u32;
            c += 1;
        }
        read.hybrid = self.pairs;
        if phyrexian > MOST_PHYREXIAN {
            return Err("more Phyrexian symbols than a cost holds");
        }
        if let Some((color, named)) = color {
            if read.hybrid != 0 {
                return Err("hybrid symbols of one kind");
            }
            read.hybrid = (PHYREXIAN_MODE << MODE_SHIFT) | phyrexian;
            if has_another_color(read.symbols, color) {
                read.hybrid |= PHYREXIAN_COLOR & named;
            }
        }
        if let Some(pair) = self.hybrid_phyrexian {
            if read.hybrid != 0 {
                return Err("hybrid symbols of one kind");
            }
            read.hybrid = (PHYREXIAN_MODE << MODE_SHIFT) | HYBRID_PHYREXIAN | pair;
        }
        if self.monocolored > 0 {
            if read.hybrid != 0 {
                return Err("hybrid symbols of one kind");
            }
            read.hybrid = (MONOCOLORED_MODE << MODE_SHIFT) | self.monocolored;
        }
        let mut colorless = 0;
        c = 0;
        while c < 5 {
            read.symbols[c] += self.colorless[c];
            colorless |= (self.colorless[c] as u32) << (3 * c);
            c += 1;
        }
        if colorless > 0 {
            if read.hybrid != 0 {
                return Err("hybrid symbols of one kind");
            }
            read.hybrid = (PHYREXIAN_MODE << MODE_SHIFT) | COLORLESS_HYBRID | colorless;
        }
        if self.snow > 0 {
            if read.hybrid != 0 {
                return Err("snow symbols beside hybrid or Phyrexian ones");
            }
            read.hybrid = (PHYREXIAN_MODE << MODE_SHIFT) | SNOW | self.snow as u32;
        }
        Ok(read)
    }
}

/// Whether `symbols`, in the order W, U, B, R, G, C, have a colored symbol of a color other than
/// the one at `color`: the color of a cost's Phyrexian symbols is then written down
/// ([`PHYREXIAN_COLOR`]).
pub const fn has_another_color(symbols: [u8; 6], color: usize) -> bool {
    let mut c = 0;
    while c < 5 {
        if c != color && symbols[c] > 0 {
            return true;
        }
        c += 1;
    }
    false
}
