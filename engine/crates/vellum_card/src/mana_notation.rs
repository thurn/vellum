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
    /// [`PHYREXIAN_MODE`] for how many of the symbols are Phyrexian, and [`MONOCOLORED_MODE`]
    /// for monocolored hybrid symbols, three bits a color in the order W, U, B, R, G.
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
/// The word counts monocolored hybrid symbols.
pub const MONOCOLORED_MODE: u32 = 2;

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

/// Reads `notation`, such as `{1}{U}`: the symbols a cost can hold
/// ([CR 107.4](https://yawgatog.com/resources/magic-rules/#R1074)), the colored and
/// colorless symbols `{W}`, `{U}`, `{B}`, `{R}`, `{G}` and `{C}`, numerical symbols such as
/// `{3}`, the variable symbol `{X}`, the two-color hybrid symbols such as `{W/U}`, with
/// their halves in either order, the monocolored hybrid symbols such as `{2/W}`, and the
/// Phyrexian symbols such as `{B/P}`
/// ([CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f)), up to three of one color
/// in a cost whose other colored symbols are of that color too, as every printed cost with
/// them is.
///
/// # Errors
///
/// What is wrong, on anything else: hybrid Phyrexian such as `{G/U/P}`, colorless hybrid such
/// as `{C/W}` and snow symbols included, Phyrexian symbols beside a symbol of another color, and
/// monocolored hybrid symbols beside two-color or Phyrexian ones, which no printed cost has.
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
        monocolored: 0,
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
                _ => return Err(CANNOT_HOLD),
            };
            if index == 6 {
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

/// The symbols written with a slash, as [`read`] counts them.
#[derive(Clone, Copy)]
struct Halved {
    /// Two-color hybrid symbols, three bits for each of [`HYBRID_PAIRS`].
    pairs: u32,
    /// Phyrexian symbols by color, W, U, B, R, G.
    phyrexian: [u8; 5],
    /// Monocolored hybrid symbols, three bits for each color, W, U, B, R, G.
    monocolored: u32,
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
        let Some(first) = color_bit(a) else {
            return Err(CANNOT_HOLD);
        };
        let mut pair = 0;
        while pair < HYBRID_PAIRS.len() && HYBRID_PAIRS[pair] != first | second {
            pair += 1;
        }
        if pair == HYBRID_PAIRS.len() {
            return Err(CANNOT_HOLD);
        }
        let shift = 3 * pair;
        if (self.pairs >> shift) & 0b111 == MOST_HYBRID {
            return Err("more hybrid symbols of one pair than a cost holds");
        }
        more.pairs += 1 << shift;
        Ok(more)
    }

    /// `read`, which has the cost's other symbols, with these.
    const fn into_cost(self, mut read: Notation) -> Result<Notation, &'static str> {
        let mut phyrexian = 0;
        let mut c = 0;
        while c < 5 {
            read.symbols[c] += self.phyrexian[c];
            phyrexian += self.phyrexian[c] as u32;
            c += 1;
        }
        read.hybrid = self.pairs;
        if phyrexian > MOST_PHYREXIAN {
            return Err("more Phyrexian symbols than a cost holds");
        }
        if phyrexian > 0 {
            if !phyrexian_of_one_color(&read) {
                return Err("Phyrexian symbols of one color, with no symbol of another");
            }
            read.hybrid = (PHYREXIAN_MODE << MODE_SHIFT) | phyrexian;
        }
        if self.monocolored > 0 {
            if read.hybrid != 0 {
                return Err("hybrid symbols of one kind");
            }
            read.hybrid = (MONOCOLORED_MODE << MODE_SHIFT) | self.monocolored;
        }
        Ok(read)
    }
}

/// Whether the colored symbols of a cost with Phyrexian symbols are all of one color, with no
/// hybrid symbol: the color of the Phyrexian symbols is then the one color the cost has.
const fn phyrexian_of_one_color(read: &Notation) -> bool {
    let mut colors = 0;
    let mut c = 0;
    while c < 5 {
        if read.symbols[c] > 0 {
            colors += 1;
        }
        c += 1;
    }
    colors == 1 && read.hybrid == 0
}
