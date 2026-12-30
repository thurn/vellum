//! The mana spent on an activated ability's X, kept on its stack entry for an effect that
//! reads it as it resolves, as Illusionary Mask's "a creature card in your hand whose mana cost
//! could be paid by some amount of, or all of, the mana you spent on {X}".
//!
//! Implements: none. Stores the mana spent on an ability for its effect.
//!
//! Only [`crate::Large`] holds it: [`crate::Small`]'s record is `()`, which holds only
//! "nothing spent" and refuses anything else with [`Full`], so a game records it by moving to
//! `Large` and a game whose cards never ask stores nothing in any stack entry.
//!
//! An ability that notes how much mana of each type was spent to activate it
//! ([`vellum_card::KeywordEffect::NoteManaAmountSpent`]) keeps that in the same record.
//!
//! An ability with no X that reads what was spent to activate it keeps that in the place of its X
//! ([`StackEntry::activation_spent`]).

use vellum_card::ManaColor;

use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue, UnsignedNumber as _};
use crate::state::{StackEntry, State};

/// How much of each kind of mana was spent, by [`ManaColor`] index: W, U, B, R, G, C.
pub type ManaAmounts = [u8; 6];

/// A layout's record of the mana spent on an ability's X ([`Layout::Spent`]).
pub trait SpentMana: Copy + Default + std::fmt::Debug + Eq + std::hash::Hash + Send + Sync {
    /// Whether the record can hold any mana.
    const SUPPORTED: bool;

    /// The mana recorded.
    fn amounts(&self) -> ManaAmounts;

    /// The record of `amounts`, if this layout can hold it.
    fn of(amounts: ManaAmounts) -> Option<Self>;
}

/// [`crate::Small`]'s record: none.
impl SpentMana for () {
    const SUPPORTED: bool = false;

    #[inline]
    fn amounts(&self) -> ManaAmounts {
        [0; 6]
    }

    #[inline]
    fn of(amounts: ManaAmounts) -> Option<()> {
        (amounts == [0; 6]).then_some(())
    }
}

/// [`crate::Large`]'s record: the amounts themselves.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Spent(ManaAmounts);

impl SpentMana for Spent {
    const SUPPORTED: bool = true;

    #[inline]
    fn amounts(&self) -> ManaAmounts {
        self.0
    }

    #[inline]
    fn of(amounts: ManaAmounts) -> Option<Spent> {
        Some(Spent(amounts))
    }
}

impl<L: Layout> StackEntry<L> {
    /// The mana spent on the ability's X as it was activated: nothing for a spell, for an
    /// ability whose effect never reads it, and for one activated with nothing spent on X.
    #[inline]
    pub fn spent_on_x(&self) -> ManaAmounts {
        self.spent.amounts()
    }

    /// Forgets the mana spent on X, of a copy of the ability, which was not activated.
    pub fn forget_spent_on_x(&mut self) {
        self.spent = L::Spent::default();
    }
}

impl<L: Layout> StackEntry<L> {
    /// What an activated ability with no X reads of the mana spent to activate it: a bit for each
    /// color spent ([`vellum_card::Amount::ActivationColorsSpent`]), for each type of mana spent
    /// ([`vellum_card::KeywordEffect::NoteManaSpent`]), or for each subtype of
    /// [`crate::GameTable::mana_marks`] that made some of it
    /// ([`vellum_card::Condition::ActivationSpentFrom`]). An ability that counts the mana from a
    /// subtype ([`vellum_card::Amount::ActivationManaFrom`]) keeps the count itself. The card
    /// table allows an ability only one of the four, and only where nothing else uses the entry's X, which holds it.
    #[inline]
    pub fn activation_spent(&self) -> u8 {
        self.x.to_u8_saturating()
    }

    /// Forgets the mana spent, of a copy of the ability, which was not activated.
    pub fn forget_activation_spent(&mut self) {
        self.x = L::Count::ZERO;
    }
}

impl<L: Layout> State<L> {
    /// Adds `spent` to what the ability being activated, the top of the stack, keeps of the mana
    /// spent on it ([`StackEntry::activation_spent`]): a manual payment spends one mana at a time.
    #[cold]
    #[inline(never)]
    pub fn record_activation_spent(&mut self, spent: u8) {
        let entry = self
            .stack
            .as_mut_slice()
            .last_mut()
            .expect("the ability being activated");
        entry.x = L::Count::from(entry.activation_spent() | spent);
    }

    /// Adds `n` to how much mana from the subtype it counts the ability being activated, the top of
    /// the stack, keeps as spent on it ([`vellum_card::Amount::ActivationManaFrom`]).
    #[cold]
    #[inline(never)]
    pub fn count_activation_spent(&mut self, n: u64) -> Result<(), Full> {
        let entry = self
            .stack
            .as_mut_slice()
            .last_mut()
            .expect("the ability being activated");
        let n = L::Count::try_from_u64(n).ok_or(Full::here())?;
        entry.x = entry.x.checked_add(n).ok_or(Full::here())?;
        Ok(())
    }

    /// Records that `amount` mana of the kind `color` was spent on the X of the ability being
    /// activated, the top of the stack, as its cost is paid.
    ///
    /// [`Full`] in a layout that cannot hold it ([`SpentMana::SUPPORTED`]).
    pub fn record_spent_on_x(&mut self, color: ManaColor, amount: u8) -> Result<(), Full> {
        let entry = self
            .stack
            .as_mut_slice()
            .last_mut()
            .expect("the ability being activated");
        let mut amounts = entry.spent.amounts();
        amounts[color.index()] = amounts[color.index()]
            .checked_add(amount)
            .ok_or(Full::here())?;
        entry.spent = L::Spent::of(amounts).ok_or(Full::here())?;
        Ok(())
    }
}
