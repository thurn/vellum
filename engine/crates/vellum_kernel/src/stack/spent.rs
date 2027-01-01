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
//! The life paid to activate an ability is in the same record, in a game with a card that asks
//! ([`crate::table::Capability::ReadsActivationLife`]) and only for an ability whose cost's own
//! parts say another amount.
//!
//! An ability with no X that reads what was spent to activate it keeps that in the place of its X
//! ([`StackEntry::activation_spent`]), and so does one that asks how many times it has resolved this
//! turn ([`StackEntry::resolutions_mut`]).

use vellum_card::ManaColor;

use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue, UnsignedNumber as _};
use crate::object::ObjectRef;
use crate::state::{StackEntry, StackItem, State, TriggeredAbility};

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

    /// The life recorded as paid to activate the ability ([`State::record_life_paid`]).
    fn life(&self) -> Option<u32>;

    /// This record with `life` as the life paid, if this layout can hold it.
    fn with_life(self, life: Option<u32>) -> Option<Self>;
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

    #[inline]
    fn life(&self) -> Option<u32> {
        None
    }

    #[inline]
    fn with_life(self, life: Option<u32>) -> Option<()> {
        life.is_none().then_some(())
    }
}

/// [`crate::Large`]'s record: the amounts themselves, and the life paid where it is recorded.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Spent {
    mana: ManaAmounts,
    life: Option<u32>,
}

impl SpentMana for Spent {
    const SUPPORTED: bool = true;

    #[inline]
    fn amounts(&self) -> ManaAmounts {
        self.mana
    }

    #[inline]
    fn of(amounts: ManaAmounts) -> Option<Spent> {
        Some(Spent {
            mana: amounts,
            life: None,
        })
    }

    #[inline]
    fn life(&self) -> Option<u32> {
        self.life
    }

    #[inline]
    fn with_life(self, life: Option<u32>) -> Option<Spent> {
        Some(Spent { life, ..self })
    }
}

impl<L: Layout> StackEntry<L> {
    /// The mana spent on the ability's X as it was activated: nothing for a spell, for an
    /// ability whose effect never reads it, and for one activated with nothing spent on X.
    #[inline]
    pub fn spent_on_x(&self) -> ManaAmounts {
        self.spent.amounts()
    }

    /// The life paid to activate the ability, where its cost's own parts do not say it
    /// ([`State::record_life_paid`]).
    #[inline]
    pub fn life_paid(&self) -> Option<u32> {
        self.spent.life()
    }

    /// Forgets the mana spent on X and the life paid, of a copy of the ability, which was not
    /// activated.
    pub fn forget_spent_on_x(&mut self) {
        self.spent = L::Spent::default();
    }
}

impl<L: Layout> StackEntry<L> {
    /// The source and number of the ability this is, and where it carries how many times that
    /// ability has resolved this turn ([`vellum_card::Amount::TimesResolvedThisTurn`]): the amount
    /// of a trigger, and the X of an activated ability, which the card table allows only where
    /// nothing else uses that X. `None` for a spell or an ability with no source. Only an ability
    /// that asks for the count carries it, and every ability with the same source and number is the
    /// same one.
    pub(crate) fn resolutions_mut(&mut self) -> Option<(ObjectRef<L>, u8, &mut L::Count)> {
        match &mut self.item {
            StackItem::Triggered { of, info } => {
                Some((of.source?, of.ability.number(), &mut info.amount))
            }
            StackItem::Activated { of, .. } => {
                let key = TriggeredAbility::of(of.ability).number();
                Some((of.source?, key, &mut self.x))
            }
            StackItem::Spell { .. } => None,
        }
    }

    /// What an activated ability with no X reads of the mana spent to activate it: a bit for each
    /// color spent ([`vellum_card::PaidAmount::ActivationColorsSpent`]), for each type of mana spent
    /// ([`vellum_card::KeywordEffect::NoteManaSpent`]), or for each subtype of
    /// [`crate::GameTable::mana_marks`] that made some of it
    /// ([`vellum_card::Condition::ActivationSpentFrom`]). An ability that counts the mana from a
    /// subtype ([`vellum_card::PaidAmount::ActivationManaFrom`]) keeps the count itself. The card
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
    /// Notes on the ability being activated, the top of the stack, how many times it has resolved
    /// this turn, which its source remembers only until it leaves the battlefield.
    #[cold]
    #[inline(never)]
    pub fn carry_resolutions(&mut self) {
        let top = self.stack.as_mut_slice().last_mut();
        let Some((source, key, _)) = top.and_then(StackEntry::resolutions_mut) else {
            return;
        };
        if self.permanent(source).is_some() {
            let n = self.resolutions(source.slot, key);
            self.announce_x(n);
        }
    }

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

    /// Counts one more creature tapped to pay for the crew ability being activated, the top of the
    /// stack, which has no X and keeps their number in its place
    /// ([`vellum_card::PaidAmount::CrewPaymentCount`]).
    ///
    /// # Errors
    ///
    /// [`Full`] if the number doesn't fit.
    pub fn count_crew_payment(&mut self) -> Result<(), Full> {
        self.count_activation_spent(1)
    }

    /// Adds `n` to how much mana from the subtype it counts the ability being activated, the top of
    /// the stack, keeps as spent on it ([`vellum_card::PaidAmount::ActivationManaFrom`]).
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
        entry.spent = L::Spent::of(amounts)
            .and_then(|spent| spent.with_life(entry.spent.life()))
            .ok_or(Full::here())?;
        Ok(())
    }

    /// Records that `life` life was paid to activate the ability on top of the stack, for
    /// [`vellum_card::PaidAmount::LifePaidToActivate`]. Only an ability that took another amount than
    /// its cost's own parts say needs it, as when life paid for its Phyrexian mana symbols.
    ///
    /// [`Full`] in a layout that cannot hold it ([`SpentMana::SUPPORTED`]).
    #[cold]
    #[inline(never)]
    pub fn record_life_paid(&mut self, life: u32) -> Result<(), Full> {
        let entry = self
            .stack
            .as_mut_slice()
            .last_mut()
            .expect("the ability being activated");
        entry.spent = (entry.spent.with_life(Some(life))).ok_or(Full::here())?;
        Ok(())
    }
}
