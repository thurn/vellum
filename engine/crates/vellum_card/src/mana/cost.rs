//! What a mana cost ([`ManaCost`]) says of itself: its mana value, its colors, its symbols counted,
//! and the same cost with mana of another kind allowed.

use super::{Hybrid, HybridCounts, ManaCost, SymbolCount};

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
    /// How many mana the symbols take that are among `own`, those of the spell's mana cost by the
    /// place of their kind, and the cost without them: what a player pays who may spend mana of any
    /// type on "that spell's mana cost" and not on its additional costs, once the first is added to
    /// the generic part. The hybrid symbols are of the mana cost with `hybrid`. {S} asks for a source and no type, so it stays (see
    /// [CR 107.4h](https://yawgatog.com/resources/magic-rules/#R1074h)).
    #[must_use]
    pub fn with_own_symbols_of_any_type(self, own: [u8; 6], hybrid: bool) -> (u64, ManaCost<N, S>) {
        let before = self.payment_symbols_of();
        let mut symbols = self.symbols;
        for (left, own) in symbols.iter_mut().zip(own) {
            let taken = (*left).min(S::from(own));
            *left -= taken;
        }
        let left = ManaCost {
            generic: self.generic,
            symbols,
            x: self.x,
            hybrid: if hybrid {
                S::Hybrid::default().with_snow(self.hybrid.snow())
            } else {
                self.hybrid
            },
        };
        (before - left.payment_symbols_of(), left)
    }

    /// [`ManaCost::payment_symbols`] of a cost that is read again.
    fn payment_symbols_of(&self) -> u64 {
        S::total_symbols(ManaCost {
            generic: (),
            symbols: self.symbols,
            x: self.x,
            hybrid: self.hybrid,
        })
    }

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
