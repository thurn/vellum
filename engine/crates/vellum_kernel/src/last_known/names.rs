//! The card names chosen for a permanent that has left the battlefield, for its abilities that read
//! every one of them ([`vellum_card::DesignationEffect::GoadNamedHere`]).
//!
//! Implements: none. The parent module keeps what is known of departed objects.

use std::fmt::Debug;
use std::hash::Hash;

use vellum_card::ChosenKind;

use crate::chosen::ChosenValue;
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::object::ObjectRef;
use crate::state::State;

/// The names a row of last-known information keeps beyond the first, which only `Large` can hold
/// ([`Layout::OtherNames`]): a source with two names rarely leaves while its ability waits, and then
/// the game goes on in `Large`.
pub trait OtherNames: Clone + Debug + Default + Eq + Hash + Send + Sync {
    /// The names, by number ([`ChosenValue::number`]).
    fn numbers(&self) -> &[u16];

    /// Adds a name.
    ///
    /// # Errors
    ///
    /// In a layout that holds none.
    fn push(&mut self, name: u16) -> Result<(), Full>;
}

/// `Small` holds none.
impl OtherNames for () {
    fn numbers(&self) -> &[u16] {
        &[]
    }

    fn push(&mut self, _: u16) -> Result<(), Full> {
        Err(Full::here())
    }
}

/// `Large` holds any number.
impl OtherNames for Vec<u16> {
    fn numbers(&self) -> &[u16] {
        self
    }

    fn push(&mut self, name: u16) -> Result<(), Full> {
        Vec::push(self, name);
        Ok(())
    }
}

/// `names` as another layout holds them.
pub(crate) fn relayout<N: OtherNames>(names: &impl OtherNames) -> N {
    let mut kept = N::default();
    for &name in names.numbers() {
        kept.push(name)
            .expect("several names, which only a layout that holds them holds");
    }
    kept
}

impl<L: Layout> State<L> {
    /// The numbers of the card names that the permanent in `slot` chose after its first, which its
    /// row keeps beside the first ([`super::choice::KnownChoices`]).
    pub(super) fn other_names(&self, slot: L::Slot) -> Result<L::OtherNames, Full> {
        let mut others = L::OtherNames::default();
        let names = self.all_chosen(slot);
        for value in names
            .filter(|value| value.kind() == ChosenKind::CardName)
            .skip(1)
        {
            others.push(value.number())?;
        }
        Ok(others)
    }

    /// Every card name chosen for `object`, in the order they were chosen, also once it has left
    /// the battlefield (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the
    /// object's last known information." Then it includes those that an ability of it chose after it
    /// left ([`State::keep_name_chosen`]).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub fn names_chosen_by(&self, object: ObjectRef<L>) -> Vec<ChosenValue<L>> {
        let kind = ChosenKind::CardName;
        if self.is_current(object) {
            return (self.all_chosen(object.slot))
                .filter(|value| value.kind() == kind)
                .collect();
        }
        let Some(row) = self.last_known(object) else {
            return Vec::new();
        };
        let others =
            (row.other_names.numbers().iter()).filter_map(|&n| ChosenValue::of_number(kind, n));
        row.chosen_of(kind).into_iter().chain(others).collect()
    }

    /// Has the last-known information of `source`, which has left the battlefield, keep the card
    /// name `value` that an ability of it just chose, for another ability of it that waits or is on
    /// the stack. With no row no other ability reads it.
    ///
    /// # Errors
    ///
    /// If the row has no room for another name.
    pub fn keep_name_chosen(
        &mut self,
        source: ObjectRef<L>,
        value: ChosenValue<L>,
    ) -> Result<(), Full> {
        if value.kind() != ChosenKind::CardName || self.names_chosen_by(source).contains(&value) {
            return Ok(());
        }
        let row = (self.last_known.as_mut_slice().iter_mut()).find(|row| row.object() == source);
        let Some(row) = row else {
            return Ok(());
        };
        if row.chosen.keep_name(value.number()) {
            return Ok(());
        }
        row.other_names.push(value.number())
    }
}
