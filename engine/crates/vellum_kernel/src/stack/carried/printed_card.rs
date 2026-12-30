//! Printed cards carried by a batched "one or more cards leave a graveyard" trigger
//! ([`Fact::PrintedCard`]), where the cards may move to hidden zones or be shuffled into a
//! library before the ability resolves (see [CR 603.10a]).
//!
//! Implements: none. Stores printed card identities in a trigger's cargo group.
//!
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a

use vellum_card::OneAtATime;

use super::{Cargo, CarriedObject, Fact, TriggerInfo};
use crate::fit::{Misfit, fits_number};
use crate::fixed::Full;
use crate::ids::CardId;
use crate::layout::{Layout, Number as _, Queue as _, UnsignedNumber as _};
use crate::state::State;

impl<L: Layout> State<L> {
    /// Has the trigger `info` carry the printed card of each distinct card in `cards`. Two copies
    /// of the same card share one row, since they copy alike. If `cards` is empty, `info` is
    /// returned unchanged and no group is allocated.
    ///
    /// # Errors
    ///
    /// If the carried-objects store has no room or no free group handle remains.
    #[cold]
    #[inline(never)]
    pub fn carry_printed_cards(
        &mut self,
        mut info: TriggerInfo<L>,
        cards: &[L::Card],
    ) -> Result<TriggerInfo<L>, Full> {
        if cards.is_empty() {
            return Ok(info);
        }
        let group = if info.carries_group() {
            info.subject
        } else {
            self.free_group()?
        };
        let before = self.carried_objects.len();
        let added = (cards.iter()).try_for_each(|&card| self.carry_printed_card(group, card));
        if added.is_err() {
            while self.carried_objects.len() > before {
                self.carried_objects.pop();
            }
        }
        added.map(|()| {
            info.subject = group;
            info
        })
    }

    /// Has `group` hold the printed `card`, once however often it is added.
    ///
    /// # Errors
    ///
    /// If the carried-objects store has no room.
    pub(crate) fn carry_printed_card(
        &mut self,
        group: L::Index,
        card: L::Card,
    ) -> Result<(), Full> {
        let index = card.index();
        let low = index.to_le_bytes()[0];
        let high = L::Count::try_from_usize(index >> 8).ok_or_else(Full::here)?;
        let exists = self.carried_objects.iter().any(|row| {
            row.group == group
                && row.what == Cargo::Fact(Fact::PrintedCard(low))
                && row.entrant == high
        });
        if exists {
            return Ok(());
        }
        self.carried_objects.push(CarriedObject {
            group,
            entrant: high,
            what: Cargo::Fact(Fact::PrintedCard(low)),
            ..CarriedObject::default()
        })
    }

    /// The printed cards carried by the trigger with `info`, in the order they were recorded.
    #[cold]
    #[inline(never)]
    pub fn carried_printed_cards(
        &self,
        info: TriggerInfo<L>,
    ) -> impl Iterator<Item = L::Card> + '_ {
        let group = info.carries_group().then_some(info.subject);
        OneAtATime(self.carried_objects.iter().filter_map(move |row| {
            let group = group?;
            match row.what {
                Cargo::Fact(Fact::PrintedCard(low)) if row.group == group => {
                    let index = (row.entrant.to_usize() << 8) | usize::from(low);
                    L::Card::try_from_index(index)
                }
                Cargo::Object(_) | Cargo::Fact(_) => None,
            }
        }))
    }

    /// Checks whether `row`'s `entrant` count (and, for a carried printed card, the card index it
    /// encodes together with the low byte) fits in layout `M`.
    pub(super) fn entrant_fits<M: Layout>(row: &CarriedObject<L>) -> Result<(), Misfit> {
        let quantity = match row.what {
            Cargo::Fact(Fact::NotedLife(_)) => "the high bits of a carried life total",
            Cargo::Fact(Fact::PrintedCard(_)) => "the high bits of a carried printed card",
            Cargo::Fact(Fact::VotedAlike(_) | Fact::VotedApart(_)) => "the voters of a ballot",
            Cargo::Object(_) | Cargo::Fact(_) => "the X of a carried permanent",
        };
        fits_number::<M::Count>(quantity, row.entrant.to_i64())?;
        if let Cargo::Fact(Fact::PrintedCard(low)) = row.what {
            let index = (row.entrant.to_usize() << 8) | usize::from(low);
            if M::Card::try_from_index(index).is_none() {
                return Err(Misfit::TooManyCards {
                    cards: index + 1,
                    indices: M::Card::COUNT,
                });
            }
        }
        Ok(())
    }
}
