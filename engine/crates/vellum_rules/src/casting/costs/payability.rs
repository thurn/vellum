//! Whether a total cost can be paid for the entry being cast (see CR 601.2g and CR 601.2h).
//!
//! Implements: none. Reads the payability of costs for the rules declared by the parent module.

use crate::bitboard::Bitboard;
use crate::card::ManaColor;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::mana;
use crate::state::{Casting, StackEntry, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::{Number as _, PaymentCost};

use super::super::activation_payment::ActivationPayment;
use super::super::assist;
use super::super::color_for_life;
use super::super::convoke;
use super::super::life_for_less;
use super::super::mana_payment::PermanentCost;
use super::super::owed;
use super::super::target_life;
use super::spent_by_entry;

/// What the payability of a cost for the entry being cast reads, found once for the many
/// costs a question tries.
pub(in crate::casting) struct Payability<L: Layout> {
    exclude: Bitboard<L::Slot>,
    /// Those of `exclude` that the cost taps, which convoke and improvise can't tap too.
    tapped: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
    other: Option<PermanentCost<L>>,
    /// The total cost by its own symbols, where the entry does not say it yet
    /// ([`super::super::for_objects`]).
    symbols: Option<PaymentCost<L>>,
}

impl<L: Layout> Payability<L> {
    pub(in crate::casting) fn of(
        s: &State<L>,
        t: &GameTable,
        entry: &StackEntry<L>,
    ) -> Payability<L> {
        Payability {
            exclude: spent_by_entry(s, t, entry),
            tapped: Bitboard::EMPTY,
            paying: mana::Paying::entry(s, t, entry, false),
            other: PermanentCost::of_entry(s, t, entry, None),
            symbols: None,
        }
    }

    /// The same, never spending any of `slots`.
    pub(in crate::casting) fn excluding(mut self, slots: Bitboard<L::Slot>) -> Payability<L> {
        self.exclude |= slots;
        self
    }

    /// The same, never spending any of `slots`, which the cost taps.
    pub(in crate::casting) fn tapping(mut self, slots: Bitboard<L::Slot>) -> Payability<L> {
        self.tapped |= slots;
        self.excluding(slots)
    }

    /// Tries a choice the entry does not say yet, with which it costs `symbols`.
    pub(in crate::casting) fn trying(&mut self, symbols: PaymentCost<L>) {
        self.symbols = Some(symbols);
    }

    /// Whether the player casting `c` can pay `cost`, counting the creatures and artifacts
    /// convoke and improvise may tap, the life its targets add ([`target_life`]) and what another
    /// player could pay for assist ([`assist`]).
    #[inline]
    pub(in crate::casting) fn covers(
        &self,
        s: &State<L>,
        t: &GameTable,
        c: &Casting<L>,
        entry: &StackEntry<L>,
        cost: PaymentCost<L>,
    ) -> Result<bool, Full> {
        Ok(self.covers_by(s, t, c, entry, cost, self.symbols)?
            || t.can(Capability::Assist)
                && assist::covers(s, t, c, entry, (cost, self.symbols), self)?)
    }

    /// [`Payability::covers`] for a cost that is `symbols` by its own symbols, where the entry does
    /// not say it yet.
    #[inline]
    pub(in crate::casting) fn covers_by(
        &self,
        s: &State<L>,
        t: &GameTable,
        c: &Casting<L>,
        entry: &StackEntry<L>,
        cost: PaymentCost<L>,
        symbols: Option<PaymentCost<L>>,
    ) -> Result<bool, Full> {
        if t.can(Capability::Phyrexian) {
            if life_for_less::undecided(t, c) {
                return life_for_less::covers(s, t, c, entry, cost, self);
            }
            if c.life_for().is_none()
                && let Some(color) = color_for_life::color_to_cast(s, t, c.player)
            {
                return self.covers_paying_for(s, t, c, entry, cost, symbols, color);
            }
            if cost.phyrexian() > 0 {
                return self.covers_paying_life(s, t, c, entry, cost, symbols);
            }
        }
        if !target_life::covers(s, t, entry, c, 0) {
            return Ok(false);
        }
        if super::super::parts::forbids_mana(t, entry) {
            return convoke::entry_pays(s, t, c, entry, cost, symbols, self.tapped, self.exclude);
        }
        let mut paying = owed::before(s, t, entry, c, self.paying);
        // Whether the cast is free of its mana cost is known of `c` alone.
        if t.can(Capability::RemembersMana) && c.free() {
            paying = paying.for_entry(t, entry, true);
        }
        paying = paying.or_colorless(t, &cost);
        // So are the multikicker payments that `c` tries.
        if !c.replicates.is_zero() {
            paying = paying.repeating(true);
        }
        // A choice of costs made for `c` is read here: `self` was found before it was.
        let chosen = c
            .cost_choice()
            .and_then(|choice| PermanentCost::of_entry(s, t, entry, Some(choice)));
        let available = match chosen.as_ref().or(self.other.as_ref()) {
            Some(other) => other
                .with_x(entry)
                .with_squad(c.replicates.to_u64())
                .payable(s, t, cost, self.exclude, paying)?,
            None => match ActivationPayment::of_entry(s, t, entry, cost, c) {
                Some(payment) => payment.owing(paying).payable(s, t, cost)?,
                None => mana::payable(s, t, c.player, cost, self.exclude, paying)?,
            },
        };
        Ok(available
            || (t.can(Capability::PaysWithObjects)
                && convoke::entry_pays(s, t, c, entry, cost, symbols, self.tapped, self.exclude)?))
    }

    /// [`Payability::covers`] for a cost whose Phyrexian symbols are not yet chosen, as X is
    /// announced: payable if it is once some of them, as many as the player's life allows, are
    /// paid with 2 life each (see CR 107.4f).
    #[cold]
    #[inline(never)]
    fn covers_paying_life(
        &self,
        s: &State<L>,
        t: &GameTable,
        c: &Casting<L>,
        entry: &StackEntry<L>,
        cost: PaymentCost<L>,
        symbols: Option<PaymentCost<L>>,
    ) -> Result<bool, Full> {
        for life in 0..=mana::life_symbols(s, t, c.player, cost.phyrexian()) {
            let mut paid = cost.paying_life(life);
            if let Some(spell) = entry.spell() {
                paid = super::with_any_mana(s, t, c, spell, paid)?;
            }
            let chosen = if life > 0 {
                c.with_phyrexian_life(life)
            } else {
                *c
            };
            if target_life::covers(s, t, entry, &chosen, 0)
                && self.covers_by(s, t, &chosen, entry, paid, symbols)?
            {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// [`Payability::covers`] while a rule lets the player pay life for the symbols of `color`, and
    /// `c` has not chosen for how many ([`color_for_life`]): payable if it is once some number of
    /// them are, and of its Phyrexian symbols of another color, as far as the player's life goes.
    #[cold]
    #[inline(never)]
    #[allow(clippy::too_many_arguments)]
    fn covers_paying_for(
        &self,
        s: &State<L>,
        t: &GameTable,
        c: &Casting<L>,
        entry: &StackEntry<L>,
        cost: PaymentCost<L>,
        symbols: Option<PaymentCost<L>>,
        color: ManaColor,
    ) -> Result<bool, Full> {
        let beside = owed::beside(s, t, entry, c);
        let others = if cost.phyrexian_color() == Some(color.index()) {
            0
        } else {
            mana::life_symbols(s, t, c.player, cost.phyrexian())
        };
        let of_x = super::symbols_of_x(s, t, entry, c, color)?;
        for phyrexian in 0..=others {
            let left = cost.paying_life(phyrexian);
            let beside = beside + 2 * u64::from(phyrexian);
            let payable = left.symbols_of(color).saturating_sub(of_x.into());
            for n in 0..=color_for_life::most(s, t, c.player, payable, beside) {
                let chosen = if phyrexian > 0 {
                    c.with_phyrexian_life(phyrexian)
                } else {
                    *c
                };
                let chosen = chosen.with_life_for(color, n);
                let mut paid = left.paying_life_of(color, n);
                if let Some(spell) = entry.spell() {
                    paid = super::with_any_mana(s, t, c, spell, paid)?;
                }
                if self.covers_by(s, t, &chosen, entry, paid, symbols)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }
}
