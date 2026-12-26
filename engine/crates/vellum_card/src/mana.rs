//! Mana: costs, the kinds of mana, and what a mana ability produces.

mod colorless;
mod debug;
mod devotion;
mod hybrid;
mod life;
mod monocolored;
mod payment;
mod phyrexian;
mod reduce;
mod repeats;
mod restriction;
mod snow;
mod terms;

pub use devotion::devotion_symbols;
pub use hybrid::Hybrid;
pub use monocolored::Monocolored;
pub use payment::{HybridCounts, SymbolCount};
pub use restriction::{ActionSet, AlsoPays, ManaRestriction, Rider};

use crate::characteristics::Colors;
use crate::effect::{Amount, Quality};
use crate::filter::Filter;

/// A mana cost: generic mana plus colored and colorless symbols, hybrid symbols, and any {X}.
///
/// A Phyrexian symbol, such as {B/P}, is held as an ordinary symbol of its color in
/// `symbols`. [`ManaCost::phyrexian`] counts how many of the symbols of one color,
/// [`ManaCost::phyrexian_color`], are Phyrexian ([CR 107.4f]): "Phyrexian mana symbols are colored mana symbols ... A Phyrexian
/// mana symbol represents a cost that can be paid either with one mana of its color or by
/// paying 2 life."
/// So the mana value and the colors read `symbols` as they would of {B}.
///
/// A hybrid Phyrexian symbol, such as {R/G/P}, is held among the hybrid symbols instead
/// ([`Hybrid::phyrexian_pair`]): "A hybrid Phyrexian mana symbol is both of its component
/// colors."
///
/// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub struct ManaCost<N = u8, S: SymbolCount = u8> {
    pub generic: N,
    /// Symbols by [`ManaColor`] index: W, U, B, R, G, C. A Phyrexian symbol is one of its
    /// color's.
    pub symbols: [S; 6],
    /// How many {X} symbols it has
    /// ([CR 107.3a](https://yawgatog.com/resources/magic-rules/#R1073a)): their value is
    /// announced as the spell is cast or the ability activated.
    pub x: u8,
    /// Its two-color hybrid symbols, such as {W/B}, its monocolored ones, such as {2/W}, its snow
    /// ones, {S} ([`ManaCost::snow`]), or how
    /// many of its symbols are Phyrexian. And whether colorless mana may pay its colored symbols
    /// ([`ManaCost::paid_with_colorless`]), which no printed cost says.
    pub hybrid: S::Hybrid,
}

// A cost is held by value in a decision's prompt and in the payloads of a pending question,
// whose sizes are asserted.
const _: () = assert!(size_of::<ManaCost>() == 12);

impl ManaCost {
    pub const NONE: ManaCost = ManaCost {
        generic: 0,
        symbols: [0; 6],
        x: 0,
        hybrid: Hybrid::NONE,
    };

    /// Whether this printed cost has any mana symbols.
    pub const fn is_empty(self) -> bool {
        if self.generic != 0 || self.x != 0 || !self.hybrid.is_empty() {
            return false;
        }
        let mut index = 0;
        while index < self.symbols.len() {
            if self.symbols[index] != 0 {
                return false;
            }
            index += 1;
        }
        true
    }

    /// A cost of generic mana and colored or colorless symbols, by [`ManaColor`] index.
    pub const fn new(generic: u8, symbols: [u8; 6]) -> ManaCost {
        ManaCost {
            generic,
            symbols,
            x: 0,
            hybrid: Hybrid::NONE,
        }
    }

    /// A cost of generic mana only, such as {3}.
    pub const fn generic(n: u8) -> ManaCost {
        ManaCost::new(n, [0; 6])
    }

    /// A cost of {X} alone, such as Thieving Skydiver's kicker.
    pub const X: ManaCost = ManaCost {
        generic: 0,
        symbols: [0; 6],
        x: 1,
        hybrid: Hybrid::NONE,
    };

    /// Whether both costs are of the same symbols. `==` is not for a `const fn`.
    pub const fn is_same_as(&self, other: &ManaCost) -> bool {
        let mut index = 0;
        while index < self.symbols.len() {
            if self.symbols[index] != other.symbols[index] {
                return false;
            }
            index += 1;
        }
        self.generic == other.generic && self.x == other.x && self.hybrid.is_same_as(other.hybrid)
    }

    /// Both costs together, X included: what
    /// ([CR 601.2f](https://yawgatog.com/resources/magic-rules/#R6012f)) totals as "the mana
    /// cost or alternative cost ..., plus all additional costs and cost increases".
    #[must_use]
    pub const fn plus(self, other: ManaCost) -> ManaCost {
        let mut sum = self;
        let (hybrid, generic) = self.hybrid_plus(&other);
        sum.generic = sum.generic.saturating_add(other.generic);
        let mut index = 0;
        while index < sum.symbols.len() {
            sum.symbols[index] = sum.symbols[index].saturating_add(other.symbols[index]);
            index += 1;
        }
        sum.x = sum.x.saturating_add(other.x);
        sum.hybrid = hybrid;
        sum.generic = sum.generic.saturating_add(generic);
        sum
    }

    /// This cost with X replaced by its announced value, as generic mana
    /// ([CR 107.4b](https://yawgatog.com/resources/magic-rules/#R1074b)): "Numerical symbols
    /// (such as {1}) and variable symbols (such as {X}) represent generic mana in costs."
    #[must_use]
    pub fn with_x(self, x: u64) -> ManaCost {
        let added = u64::from(self.x).saturating_mul(x);
        let generic = u64::from(self.generic).saturating_add(added);
        ManaCost {
            generic: u8::try_from(generic).unwrap_or(u8::MAX),
            x: 0,
            ..self
        }
    }

    /// The mana value ([CR 202.3](https://yawgatog.com/resources/magic-rules/#R2023)): "The
    /// mana value of an object is a number equal to the total amount of mana in its mana cost,
    /// regardless of color."
    ///
    /// A hybrid symbol counts one ([CR 202.3f]): "When calculating the mana value of an object
    /// with a hybrid mana symbol in its mana cost, use the largest component of each hybrid
    /// symbol." Both halves of a two-color hybrid symbol are one mana, and {2/W} counts two.
    ///
    /// [CR 202.3f]: https://yawgatog.com/resources/magic-rules/#R2023f
    pub fn mana_value(self) -> u8 {
        u8::try_from(self.mana_value_with_x(0)).unwrap_or(u8::MAX)
    }

    /// [`ManaCost::mana_value`] while each {X} is `x`, as it is for a spell on the stack
    /// ([CR 202.3e]): "X is treated as the number chosen for it while the object is on the
    /// stack." More than [`ManaCost::total`], the least mana that pays the cost, where it has a
    /// monocolored hybrid symbol.
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    #[inline]
    pub fn mana_value_with_x(self, x: u64) -> u64 {
        let single = self.symbols.iter().map(|&n| u32::from(n)).sum::<u32>();
        let hybrid = if self.hybrid.is_empty() {
            0
        } else {
            self.hybrid.mana_value()
        };
        (u64::from(self.generic) + u64::from(single) + u64::from(hybrid))
            .saturating_add(u64::from(self.x).saturating_mul(x))
    }

    /// This cost with every colored and hybrid symbol moved into its generic part, leaving
    /// `{C}` and `{S}` symbols untouched: what a player pays when they may spend mana as though it were
    /// mana of any color (see [CR 107.4c], see [CR 107.4e]).
    ///
    /// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    #[must_use]
    pub fn as_any_color(self) -> ManaCost {
        let colored = self.symbols[..5]
            .iter()
            .copied()
            .fold(0u8, u8::saturating_add);
        let snow = self.hybrid.snow();
        let hybrid = if self.hybrid.is_empty() || snow > 0 {
            0
        } else {
            u8::try_from(self.hybrid.total_cold()).unwrap_or(u8::MAX)
        };
        let mut symbols = [0u8; 6];
        symbols[5] = self.symbols[5];
        ManaCost {
            generic: self.generic.saturating_add(colored).saturating_add(hybrid),
            symbols,
            x: self.x,
            hybrid: Hybrid::NONE.with_snow(snow),
        }
    }
}

impl<S: SymbolCount> ManaCost<u64, S> {
    /// This cost with every symbol but `{S}` moved into its generic part, `{C}` symbols too: how a player
    /// may pay it when "mana of any type can be spent" ([CR 609.4b]): "this affects only how the
    /// player may pay a cost. It doesn't change that cost, and it doesn't change what mana was
    /// actually spent to pay that cost."
    ///
    /// [CR 609.4b]: https://yawgatog.com/resources/magic-rules/#R6094b
    #[must_use]
    pub fn as_any_type(self) -> ManaCost<u64, S> {
        ManaCost {
            generic: (self.generic).saturating_add(S::total_symbols(self) - u64::from(self.snow())),
            symbols: [S::NO_SYMBOLS; 6],
            x: self.x,
            hybrid: S::Hybrid::default().with_snow(self.snow()),
        }
    }
}

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// How many mana its colored and hybrid symbols take, and the cost without them, its `{C}`
    /// and `{S}` symbols left: what a player pays who may spend mana as though it were mana of any color,
    /// once the first is added to the generic part (see [CR 107.4c], see [CR 107.4e]).
    ///
    /// [CR 107.4c]: https://yawgatog.com/resources/magic-rules/#R1074c
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    #[must_use]
    pub fn in_any_color(self) -> (u64, ManaCost<N, S>) {
        let colorless = self.symbols[5];
        let mut symbols = [S::NO_SYMBOLS; 6];
        symbols[5] = colorless;
        let snow = self.snow();
        let (generic, x) = (self.generic, self.x);
        let all = S::total_symbols(ManaCost {
            generic: (),
            symbols: self.symbols,
            x,
            hybrid: self.hybrid,
        });
        let left = ManaCost {
            generic,
            symbols,
            x,
            hybrid: S::Hybrid::default().with_snow(snow),
        };
        (all - colorless.into() - u64::from(snow), left)
    }
}

impl<N, S: SymbolCount> ManaCost<N, S> {
    /// Changes the representation of the generic part, keeping the printed symbols.
    #[inline]
    pub fn map_generic<M>(self, convert: impl FnOnce(N) -> M) -> ManaCost<M, S> {
        ManaCost {
            generic: convert(self.generic),
            symbols: self.symbols,
            x: self.x,
            hybrid: self.hybrid,
        }
    }

    /// How many colored and colorless symbols it has, each hybrid symbol one of them
    /// ([CR 107.4e]): "A hybrid mana symbol is also a colored mana symbol".
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    #[inline]
    pub fn payment_symbols(self) -> u64 {
        S::total_symbols(self)
    }

    /// How many of its symbols are Phyrexian, from 0 to 3, all of the color
    /// [`ManaCost::phyrexian_color`] gives, or one hybrid Phyrexian symbol.
    #[inline]
    pub fn phyrexian(&self) -> u8 {
        self.hybrid.phyrexian()
    }

    /// The color of its Phyrexian symbols, by [`ManaColor`] index: the one that `hybrid` names,
    /// or else the one color among its colored symbols. None when it has no Phyrexian symbol, or a hybrid one, which has two.
    pub fn phyrexian_color(&self) -> Option<usize> {
        if self.phyrexian() == 0 || self.hybrid.phyrexian_pair().is_some() {
            return None;
        }
        if let Some(named) = self.hybrid.named_phyrexian_color() {
            return Some(usize::from(named));
        }
        let mut c = 0;
        while c < 5 {
            if self.symbols[c] != S::NO_SYMBOLS {
                return Some(c);
            }
            c += 1;
        }
        None
    }

    /// The cost left once `life` of its Phyrexian symbols are paid with 2 life each
    /// ([CR 107.4f]): those symbols are gone, and the rest of its Phyrexian symbols are
    /// ordinary symbols of their color, to be paid with mana.
    ///
    /// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
    #[must_use]
    pub fn paying_life(mut self, life: u8) -> ManaCost<N, S> {
        if let Some(color) = self.phyrexian_color() {
            let n = life.min(self.phyrexian());
            self.symbols[color] -= S::from(n);
        } else if life > 0
            && let Some(pair) = self.hybrid.phyrexian_pair()
        {
            // The symbol is held among the hybrid ones, not the plain ones.
            self.hybrid = self.hybrid.without_one(Hybrid::PAIRS[usize::from(pair)]);
        }
        self.hybrid = self.hybrid.with_phyrexian(0);
        self
    }
}

impl<N> ManaCost<N> {
    /// How many colored, colorless and hybrid symbols the compact cost holds. Monocolored hybrid
    /// symbols count the least mana that pays them ([`Monocolored::least_mana`]).
    #[inline]
    pub fn symbol_count(self) -> u32 {
        let single = self.symbols.iter().map(|&n| u32::from(n)).sum::<u32>();
        if self.hybrid.is_empty() {
            single
        } else {
            single + self.hybrid.total_cold()
        }
    }
}

impl<N> ManaCost<N> {
    /// The colors of its colored symbols, a bit per [`ManaColor`] index, colorless {C}
    /// excluded: both halves of each hybrid symbol ([CR 202.2d]): "An object with one or more
    /// hybrid mana symbols ... in its mana cost is all of the colors of those mana symbols".
    ///
    /// [CR 202.2d]: https://yawgatog.com/resources/magic-rules/#R2022d
    pub const fn color_bits(&self) -> u8 {
        let mut bits = self.hybrid.colors();
        let mut c = 0;
        while c < 5 {
            if self.symbols[c] > 0 {
                bits |= 1 << c;
            }
            c += 1;
        }
        bits
    }
}

impl<N: Copy + Into<u64>, S: SymbolCount> ManaCost<N, S> {
    /// The amount of mana paying it takes once X is `x`.
    pub fn total(self, x: u64) -> u64 {
        self.generic
            .into()
            .saturating_add(self.payment_symbols())
            .saturating_add(u64::from(self.x).saturating_mul(x))
    }

    pub fn is_zero(self) -> bool {
        self.total(0) == 0 && self.x == 0
    }
}

/// Every field, but `hybrid` only where the cost has a hybrid or a Phyrexian symbol: a cost of
/// neither hashes as it did before costs held them, so the states the benchmark corpora pin by
/// their hashes still hash the same, and the many hashes of decisions that carry a cost hash no
/// more.
impl<N: std::hash::Hash, S: SymbolCount> std::hash::Hash for ManaCost<N, S> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.generic.hash(h);
        self.symbols.hash(h);
        self.x.hash(h);
        if !self.hybrid.is_empty() {
            self.hybrid.hash(h);
        }
    }
}

/// A kind of mana: the five colors and colorless.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ManaColor {
    White,
    Blue,
    Black,
    Red,
    Green,
    Colorless,
}

impl ManaColor {
    /// Every kind, in the order W, U, B, R, G, C that indexes [`ManaCost::symbols`].
    pub const ALL: [ManaColor; 6] = [
        ManaColor::White,
        ManaColor::Blue,
        ManaColor::Black,
        ManaColor::Red,
        ManaColor::Green,
        ManaColor::Colorless,
    ];

    /// Its index in [`ManaColor::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }
}

// `ManaColor::index` is the discriminant, so `ManaColor::ALL` lists the kinds in declaration
// order.
const _: () = {
    let mut i = 0;
    while i < ManaColor::ALL.len() {
        assert!(ManaColor::ALL[i].index() == i);
        i += 1;
    }
};

/// What a mana ability can produce: a set of [`ManaColor`]s and how much.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ManaSet {
    /// A bit per [`ManaColor`].
    pub colors: u8,
    pub amount: u8,
}

impl ManaSet {
    pub const NONE: ManaSet = ManaSet {
        colors: 0,
        amount: 0,
    };

    /// One mana of one kind.
    pub const fn one(color: ManaColor) -> ManaSet {
        ManaSet {
            colors: 1 << color.index(),
            amount: 1,
        }
    }

    /// `amount` mana of one kind, as "Add {U}{U}." says.
    pub const fn of(color: ManaColor, amount: u8) -> ManaSet {
        ManaSet {
            colors: 1 << color.index(),
            amount,
        }
    }

    /// `amount` mana of any one color, as "Add three mana of any one color." says: the
    /// five colors, not colorless.
    pub const fn any_color(amount: u8) -> ManaSet {
        ManaSet {
            colors: 0b1_1111,
            amount,
        }
    }

    pub fn includes(self, color: ManaColor) -> bool {
        self.colors & (1 << color.index()) != 0
    }
}

/// One part of what a mana ability makes: `amount` units of mana of the kinds in `kinds`. A
/// mana ability's product is a list of terms ([`crate::Ability::product`]), so "Add {W}{U}."
/// is a term of {W} and a term of {U}, and "Add {B} for each Swamp you control." is one term
/// whose amount counts the Swamps.
///
/// Where `kinds` has more than one kind, `uniform` says how the kinds are chosen
/// ([CR 106.1b]): "There are six types of mana: white, blue, black, red, green, and
/// colorless." With
/// `uniform` false each unit may be any kind of `kinds`, chosen apart, as "Add {W}{W}, {W}{U},
/// or {U}{U}." makes two units each white or blue. With `uniform` true all its units are one
/// kind chosen from `kinds`, as "Add three mana of any one color." says. Of a term of one
/// kind, `uniform` says nothing, and the builders set it false.
///
/// [CR 106.1b]: https://yawgatog.com/resources/magic-rules/#R1061b
/// The kinds of mana a [`Term`] can produce, fixed or read from the game state.
///
/// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kinds {
    /// A fixed set of mana types, a bit per [`ManaColor`].
    Fixed(u8),
    /// Any type of mana that a permanent matching the filter could produce ([CR 106.7]):
    /// "Some abilities produce mana based on the type of mana another permanent or permanents
    /// 'could produce.' The type of mana a permanent could produce at any time includes any
    /// type of mana that an ability of that permanent would produce if the ability were to
    /// resolve at that time, taking into account any applicable replacement effects in any
    /// possible order."
    CouldProduce(&'static Filter),
    /// The colors of the cards exiled with the source by a linked ability.
    ColorsOfExiledWithThis,
    /// This color if a card exiled with the source by a linked ability has it, and otherwise no
    /// mana: one of the five terms of "For each color among the exiled cards used to craft this
    /// creature, add one mana of that color." ([`Term::if_exiled`]).
    IfExiledWithThis(ManaColor),
    /// "Add one mana of `color` if you control a permanent of that color": yields 1 mana of
    /// `color` when the controller controls at least one permanent with `color` (including
    /// multicolored permanents, without overcounting), else none
    /// ([`Term::EACH_COLOR_AMONG_YOUR_PERMANENTS`]).
    IfControlsColor(ManaColor),
    /// The colors of the ability's source ([CR 105.2]): "An object can be one or more of the five
    /// colors, or it can be no color at all." A source with no color makes no mana. The colors
    /// are those it has as the ability is activated, after every effect that changes them.
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    ColorsOfThis,
    /// The colors of the controller's commander's identity (`GameTable::commander_identity`).
    CommanderIdentity,
    /// The color the source permanent chose as it entered ([`crate::ChosenKind::Color`]), as
    /// Heraldic Banner and Coldsteel Heart produce. With no chosen color, produces no mana.
    Chosen,
    /// Any color among the cards in the controller's graveyard that the filter, one of type
    /// lines, accepts, as The Grey Havens' "any color among legendary creature cards in your
    /// graveyard". With none, produces no mana ([CR 106.5]): "If an ability would produce one
    /// or more mana of an undefined type, it produces no mana instead."
    ///
    /// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
    ColorsOfMatchingInGraveyard(&'static Filter),
    /// Any color among the permanents the filter accepts, as Plaza of Heroes' "any color among
    /// legendary permanents you control". The colors are those they have as the ability is
    /// activated. With none, produces no mana (see [CR 106.5]).
    ///
    /// [CR 106.5]: https://yawgatog.com/resources/magic-rules/#R1065
    ColorsAmong(&'static Filter),
    /// One color that the player chooses as the ability resolves, as much of it as their
    /// devotion to that color ([`Term::devotion_to_chosen`]): Nyx Lotus. The term's amount is
    /// the devotion to all five colors, which is no smaller than to any one of them.
    DevotionColor,
    /// Any of the five colors, a different one for each unit of the term: "Add two mana of
    /// different colors." Such a term is the whole product of its ability
    /// ([`Term::different_colors`]).
    DifferentColors,
}

/// What is left of a [`Term::different_colors`] after some of its colors are chosen, by the
/// number of units left.
static DIFFERENT_LEFT: [[Term; 1]; 4] = [
    [Term::of_different_colors(1)],
    [Term::of_different_colors(2)],
    [Term::of_different_colors(3)],
    [Term::of_different_colors(4)],
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Term {
    /// The kinds of mana this term can produce.
    pub kinds: Kinds,
    pub amount: Amount,
    pub uniform: bool,
}

impl Term {
    /// `amount` mana of one kind, as "{U}{U}" in "Add {U}{U}." says.
    pub const fn of(color: ManaColor, amount: u8) -> Term {
        Term {
            kinds: Kinds::Fixed(1 << color.index()),
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// One mana of one kind, as "{W}" in "Add {W}{U}." says.
    pub const fn one(color: ManaColor) -> Term {
        Term::of(color, 1)
    }

    /// `amount` mana of one kind for each of what `amount` counts, as "Add {B} for each Swamp
    /// you control." says.
    pub const fn counted(color: ManaColor, amount: Amount) -> Term {
        Term {
            kinds: Kinds::Fixed(1 << color.index()),
            amount,
            uniform: false,
        }
    }

    /// `amount` units, each of any kind of `kinds` chosen apart, as "Add {W}{W}, {W}{U}, or
    /// {U}{U}." says of two units of {W} and {U}.
    pub const fn each_of(kinds: u8, amount: u8) -> Term {
        Term {
            kinds: Kinds::Fixed(kinds),
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// `amount` mana in any combination of colors, each unit's color chosen apart, as "Add X mana
    /// in any combination of colors." says with [`Amount::X`], the X of the ability's own cost
    /// (see [CR 107.3a]). Wizard's Rockets.
    ///
    /// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
    pub const fn any_combination(amount: Amount) -> Term {
        Term {
            kinds: Kinds::Fixed(ManaSet::any_color(1).colors),
            amount,
            uniform: false,
        }
    }

    /// `amount` mana, each of a different color, as "Add two mana of different colors." says
    /// ([`Kinds::DifferentColors`]).
    ///
    /// # Panics
    ///
    /// Unless `amount` is two to five.
    pub const fn different_colors(amount: u8) -> Term {
        assert!(
            2 <= amount && amount <= 5,
            "two to five different colors can be named"
        );
        Term::of_different_colors(amount)
    }

    const fn of_different_colors(amount: u8) -> Term {
        Term {
            kinds: Kinds::DifferentColors,
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// Whether tapping for this term during a payment asks its player for colors: devotion's
    /// one color and each of the different colors are planned apart (see CR 106.4).
    pub const fn asks_color_as_paid(self) -> bool {
        matches!(self.kinds, Kinds::DevotionColor | Kinds::DifferentColors)
    }

    /// The product that asks for the last `units` colors of a [`Term::different_colors`].
    pub fn different_colors_left(units: u8) -> &'static [Term] {
        &DIFFERENT_LEFT[usize::from(units) - 1]
    }

    /// One mana of any type that a permanent matching `filter` could produce ([CR 106.7]).
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    pub const fn could_produce(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::CouldProduce(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// `amount` mana of one type, chosen from those a permanent matching `filter` could produce
    /// (see [CR 106.7]), as where a card adds three mana of that type instead.
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    pub const fn could_produce_uniform(filter: &'static Filter, amount: Amount) -> Term {
        Term {
            kinds: Kinds::CouldProduce(filter),
            amount,
            uniform: true,
        }
    }

    /// One mana of any color among the cards in your graveyard that `filter` accepts
    /// ([`Kinds::ColorsOfMatchingInGraveyard`]).
    pub const fn colors_in_graveyard(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::ColorsOfMatchingInGraveyard(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of any color among the permanents `filter` accepts ([`Kinds::ColorsAmong`]).
    pub const fn colors_among(filter: &'static Filter) -> Term {
        Term {
            kinds: Kinds::ColorsAmong(filter),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of any of the colors of the cards exiled with this permanent.
    pub const fn colors_of_exiled_with_this() -> Term {
        Term {
            kinds: Kinds::ColorsOfExiledWithThis,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "Add one mana of any of this creature's colors." ([`Kinds::ColorsOfThis`]), as Tazri,
    /// Stalwart Survivor gives each creature its controller has.
    pub const fn colors_of_this() -> Term {
        Term {
            kinds: Kinds::ColorsOfThis,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// One mana of `color` if a card exiled with this permanent has it
    /// ([`Kinds::IfExiledWithThis`]).
    const fn if_exiled(color: ManaColor) -> Term {
        Term {
            kinds: Kinds::IfExiledWithThis(color),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "For each color among the exiled cards used to craft this creature, add one mana of that
    /// color.", as Sunbird Effigy says: the product of its [`crate::Ability::mana_of`].
    pub const EACH_EXILED_COLOR: [Term; 5] = [
        Term::if_exiled(ManaColor::White),
        Term::if_exiled(ManaColor::Blue),
        Term::if_exiled(ManaColor::Black),
        Term::if_exiled(ManaColor::Red),
        Term::if_exiled(ManaColor::Green),
    ];

    /// One mana of `color` if you control a permanent of it ([`Kinds::IfControlsColor`]).
    const fn if_controls(color: ManaColor) -> Term {
        Term {
            kinds: Kinds::IfControlsColor(color),
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "For each color among permanents you control, add one mana of that color.", as
    /// Faeburrow Elder says: the product of its [`crate::Ability::mana_of`].
    pub const EACH_COLOR_AMONG_YOUR_PERMANENTS: [Term; 5] = [
        Term::if_controls(ManaColor::White),
        Term::if_controls(ManaColor::Blue),
        Term::if_controls(ManaColor::Black),
        Term::if_controls(ManaColor::Red),
        Term::if_controls(ManaColor::Green),
    ];

    /// "For each color among monocolored permanents you control, add one mana of that color.",
    /// as Tarnation Vista says: the product of its [`crate::Ability::mana_of`]. A monocolored
    /// permanent has one color, so each term asks for the colors among those of its color
    /// (CR 105.2a: "A monocolored object is exactly one of the five colors.").
    pub const EACH_MONOCOLORED_COLOR: [Term; 5] = {
        use crate::effect::build::{permanents, yours};
        macro_rules! among {
            ($mana:ident, $color:expr) => {
                Term::counted(
                    ManaColor::$mana,
                    Amount::Distinct(
                        Quality::Color,
                        &permanents(Filter::All(&[
                            Filter::Colors($color),
                            Filter::Not(&Filter::Multicolored),
                            yours(),
                        ])),
                    ),
                )
            };
        }
        [
            among!(White, Colors::WHITE),
            among!(Blue, Colors::BLUE),
            among!(Black, Colors::BLACK),
            among!(Red, Colors::RED),
            among!(Green, Colors::GREEN),
        ]
    };

    /// `amount` mana of colors in the commander's identity ([`Kinds::CommanderIdentity`]).
    pub const fn commander_identity(amount: u8) -> Term {
        Term {
            kinds: Kinds::CommanderIdentity,
            amount: Amount::Fixed(amount),
            uniform: false,
        }
    }

    /// One mana of the color the source permanent chose as it entered ([`Kinds::Chosen`]).
    pub const fn chosen_color() -> Term {
        Term {
            kinds: Kinds::Chosen,
            amount: Amount::Fixed(1),
            uniform: false,
        }
    }

    /// "Choose a color. Add an amount of mana of that color equal to your devotion to that
    /// color." ([`Kinds::DevotionColor`], see [CR 700.5]).
    ///
    /// [CR 700.5]: https://yawgatog.com/resources/magic-rules/#R7005
    pub const fn devotion_to_chosen() -> Term {
        Term {
            kinds: Kinds::DevotionColor,
            amount: Amount::Devotion {
                players: crate::Players::You,
                colors: Colors::ALL,
            },
            uniform: true,
        }
    }

    /// The term of a [`ManaSet`]: `amount` mana of one kind of its colors.
    pub const fn of_set(set: ManaSet) -> Term {
        Term {
            kinds: Kinds::Fixed(set.colors),
            amount: Amount::Fixed(set.amount),
            uniform: set.colors.count_ones() > 1,
        }
    }

    /// The [`ManaSet`] that says the same as this term, if one does: a fixed amount, of one
    /// kind, of units of one kind together ([`Term::uniform`]), or a single unit.
    pub const fn as_set(self) -> Option<ManaSet> {
        let (Kinds::Fixed(colors), Amount::Fixed(amount)) = (self.kinds, self.amount) else {
            return None;
        };
        if colors.is_power_of_two() || self.uniform || amount == 1 {
            Some(ManaSet { colors, amount })
        } else {
            None
        }
    }
}

/// A mana cost in Scryfall's notation, parsed at compile time: `mana("{1}{U}")`. For costs
/// that are not a card's printed mana cost, such as a kicker cost or what "unless they pay"
/// asks for.
///
/// It reads the symbols a [`ManaCost`] can hold, as [`crate::mana_notation::read`] says.
///
/// # Panics
///
/// On anything else, and on Phyrexian and snow symbols [`crate::mana_notation::read`] refuses: in a `const` or `static`, at compile time.
pub const fn mana(notation: &str) -> ManaCost {
    match parse_mana(notation) {
        Ok(cost) => cost,
        Err(why) => panic!("{}", why),
    }
}

/// Parses a printed mana cost supplied at runtime.
///
/// # Errors
///
/// The notation contains a symbol this cost cannot represent.
pub const fn parse_mana(notation: &str) -> Result<ManaCost, &'static str> {
    match crate::mana_notation::read(notation) {
        // The notation's symbols are in the order W, U, B, R, G, C, as `ManaColor` indexes
        // them.
        Ok(read) => Ok(ManaCost {
            generic: read.generic,
            symbols: read.symbols,
            x: read.x,
            hybrid: Hybrid::of_word(read.hybrid),
        }),
        Err(why) => Err(why),
    }
}

/// The intrinsic mana ability of each basic land type, in the order of
/// [`crate::BasicLandTypes`] and of the mana each makes, W, U, B, R, G ([CR 305.6]): "An
/// object with the land card type and a basic land type has the intrinsic ability '{T}: Add
/// [mana symbol],' even if the text box doesn't actually contain that text or the object has
/// no text box. For Plains, [mana symbol] is {W}; for Islands, {U}; for Swamps, {B}; for
/// Mountains, {R}; and for Forests, {G}." The engine activates one of these for a land that
/// has the ability without its face writing it out ([`crate::Keywords::PLAINS_MANA`]).
///
/// [CR 305.6]: https://yawgatog.com/resources/magic-rules/#R3056
pub static INTRINSIC_MANA: [crate::Ability; 5] = [
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Red)),
    crate::Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
];

#[cfg(test)]
mod tests;
