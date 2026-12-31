//! The running mana value of the cards picked to collect evidence.

use vellum_engine::state::{CastStep, MOST_OUTLET_CARDS, Pending};
use vellum_engine::{Layout, SlotId as _};
use vellum_messages::Msg;

use super::{Objects, card};
use crate::prompt::held::Table;
use crate::protocol::ObjectId;
use crate::script::Subject;

#[derive(Clone, Debug)]
pub(super) struct Evidence {
    need: u16,
    /// The most cards that may still be picked, by what the payment has room for.
    pub(super) most: u16,
    /// The engine takes the chosen cards from the bottom of the graveyard up.
    cards: Vec<(ObjectId, u64)>,
    /// Cards already chosen before the engine paused to ask the session.
    chosen: Vec<Subject>,
    first: usize,
    paid: u64,
}

impl Evidence {
    pub(super) fn open<L: Layout>(table: &Table<'_, L>, cards: &[ObjectId], need: u16) -> Self {
        // The cards of a mana ability that collects evidence are kept apart, and fewer of them.
        let (payment, most) = match table.s.pending() {
            Pending::Casting(casting) => match &casting.step {
                CastStep::Objects(payment) => (Some(payment.chosen), u8::MAX),
                CastStep::Outlet { paid, .. } => (Some(paid.slots()), MOST_OUTLET_CARDS),
                _ => (None, u8::MAX),
            },
            Pending::Outlet { paid, .. } => (Some(paid.slots()), MOST_OUTLET_CARDS),
            _ => (None, u8::MAX),
        };
        let chosen = payment.map_or_else(Vec::new, |chosen| {
            table
                .shown
                .unstacked(chosen)
                .sorted(|slot| ObjectId(slot.num()))
                .into_iter()
                .map(card)
                .collect()
        });
        let cards: Vec<_> = cards
            .iter()
            .rev()
            .filter_map(|&id| {
                let slot = L::Slot::from_num(id.0)?;
                Some((id, table.shown.mana_value(table.t, slot)))
            })
            .collect();
        let first = cards
            .iter()
            .rposition(|&(slot, _)| chosen.contains(&card(slot)))
            .map_or(0, |index| index + 1);
        let paid = cards
            .iter()
            .filter(|&&(slot, _)| chosen.contains(&card(slot)))
            .map(|&(_, value)| value)
            .sum();
        let most = u16::from(most).saturating_sub(u16::try_from(chosen.len()).unwrap_or(u16::MAX));
        Self {
            need,
            most,
            cards,
            chosen,
            first,
            paid,
        }
    }

    fn total(&self, picked: &[Subject]) -> u64 {
        self.paid
            + self
                .cards
                .iter()
                .filter(|&&(slot, _)| picked.contains(&card(slot)))
                .map(|&(_, value)| value)
                .sum::<u64>()
    }

    pub(super) fn ready(&self, picked: &[Subject]) -> bool {
        self.total(picked) >= u64::from(self.need)
            && self.cards.iter().all(|&(slot, _)| {
                let on = card(slot);
                !picked.contains(&on) || self.can_add(picked, on)
            })
    }

    /// A zero-value card only becomes available after earlier picks reach the total.
    pub(super) fn can_add(&self, picked: &[Subject], on: Subject) -> bool {
        let mut total = self.paid;
        for &(slot, value) in self.cards.iter().skip(self.first) {
            if card(slot) == on {
                return value > 0 || total >= u64::from(self.need);
            }
            if picked.contains(&card(slot)) {
                total += value;
            }
        }
        false
    }

    pub(super) fn blocked<'a>(
        &'a self,
        picked: &'a [Subject],
    ) -> impl Iterator<Item = ObjectId> + 'a {
        self.cards.iter().filter_map(|&(slot, _)| {
            let on = card(slot);
            (!self.chosen.contains(&on) && !picked.contains(&on) && !self.can_add(picked, on))
                .then_some(slot)
        })
    }

    pub(super) fn is_chosen(&self, on: Subject) -> bool {
        self.chosen.contains(&on)
    }

    /// The button counts the total mana value picked, not the cards (`VBLoMG5n7uQ 46:49`), so the
    /// player compares it with the number in the sentence over the cards.
    pub(super) fn submit(&self, picked: &[Subject]) -> Msg {
        Msg::prompt_collect_evidence_submit(i64::try_from(self.total(picked)).unwrap_or(i64::MAX))
    }
}

impl Objects {
    pub(super) fn evidence_has(&self, on: Subject) -> bool {
        self.evidence
            .as_ref()
            .is_some_and(|evidence| evidence.is_chosen(on))
    }

    pub(super) fn blocked_by_evidence(&self) -> impl Iterator<Item = ObjectId> + '_ {
        self.evidence
            .iter()
            .flat_map(|evidence| evidence.blocked(&self.picked))
    }
}
