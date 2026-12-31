//! A choice can compare targets or cards with one another. Each pick rules out cards
//! that would exceed the total or fail the required creature type comparison.

use vellum_engine::{Layout, SlotId as _, Together as Rules, targets_together};
use vellum_messages::Msg;

use super::{Objects, card};
use crate::prompt::held::Table;
use crate::protocol::ObjectId;
use crate::script::Subject;

#[derive(Clone, Debug)]
pub(super) struct Together {
    /// The cards that share each creature type, where the targets must share one, or each pair that
    /// shares none, where the two must not.
    sharing: Option<Vec<Vec<ObjectId>>>,
    /// The maximum total and what each card adds.
    total: Option<Total>,
}

/// The upper bound on the sum of the selected values.
#[derive(Clone, Debug)]
struct Total {
    limit: i64,
    counts: Vec<(ObjectId, i64)>,
}

impl Total {
    fn of(&self, picked: &[Subject]) -> i64 {
        (self.counts.iter())
            .filter(|&&(slot, _)| picked.contains(&card(slot)))
            .fold(0_i64, |sum, &(_, n)| sum.saturating_add(n))
    }
}

impl Together {
    /// What the targets asked for now may be together, if they are compared, with each card
    /// that stands for one of `offered` counted as that one is.
    pub(super) fn open<L: Layout>(table: &Table<'_, L>, offered: &[Subject]) -> Option<Self> {
        let Rules { sharing, total } = targets_together(table.shown, table.t)?;
        let offered: Vec<ObjectId> = (offered.iter())
            .filter_map(|on| match *on {
                Subject::Object { slot } => Some(slot),
                _ => None,
            })
            .collect();
        let stand_ins = table.stand_ins(&offered);
        let cards = |slot: L::Slot| {
            let own = ObjectId(slot.num());
            let others = (stand_ins.iter()).filter(move |&&(_, stands_for)| stands_for == own);
            std::iter::once(own).chain(others.map(|&(stand_in, _)| stand_in))
        };
        Some(Self {
            sharing: sharing.map(|groups| {
                (groups.into_iter())
                    .map(|group| {
                        let slots = group.one_per_stack().sorted(|slot| slot).into_iter();
                        slots.flat_map(&cards).collect()
                    })
                    .collect()
            }),
            total: total.map(|total| Total {
                limit: total.limit,
                counts: (total.counts.into_iter())
                    .flat_map(|(slot, n)| cards(slot).map(move |card| (card, n)))
                    .collect(),
            }),
        })
    }

    /// The rules ask for one card at a time. While the player edits the whole selection,
    /// use the same printed limit and the same values as the resolving look.
    pub(super) fn look<L: Layout>(table: &Table<'_, L>, offered: &[ObjectId]) -> Option<Self> {
        let entry = table.s.stack().last()?;
        let choice = crate::protocol::asker::look_total(table.t, table.s, table.d?, entry)?;
        let counts = offered
            .iter()
            .map(|&id| {
                let slot = L::Slot::from_num(id.0).expect("an offered library card has a slot");
                (id, table.shown.filter_stat(table.t, slot, choice.stat))
            })
            .collect();
        Some(Self {
            sharing: None,
            total: Some(Total {
                limit: choice.total,
                counts,
            }),
        })
    }

    /// Whether `slot` can be picked beside `picked`.
    fn fits(&self, picked: &[Subject], slot: ObjectId) -> bool {
        let shares = self.sharing.as_ref().is_none_or(|groups| {
            groups.iter().any(|group| {
                group.contains(&slot)
                    && (picked.iter()).all(|&on| group.iter().any(|&member| card(member) == on))
            })
        });
        shares
            && self.total.as_ref().is_none_or(|total| {
                let own = total.counts.iter().find(|(card, _)| *card == slot);
                own.is_some_and(|(_, n)| total.of(picked).saturating_add(*n) <= total.limit)
            })
    }

    /// The button that answers with `picked`: what they come to against the limit.
    pub(super) fn submit(&self, picked: &[Subject]) -> Option<Msg> {
        let total = self.total.as_ref()?;
        Some(Msg::prompt_submit_total(total.of(picked), total.limit))
    }
}

impl Objects {
    /// Whether the objects picked rule out picking `on` too.
    pub(super) fn ruled_out(&self, on: Subject) -> bool {
        let Subject::Object { slot } = on else {
            return false;
        };
        !self.picked.contains(&on)
            && (self.limit.misses_total(&self.picked, slot)
                || (self.together.as_ref())
                    .is_some_and(|together| !together.fits(&self.picked, slot)))
    }

    /// The cards of the tray the targets picked rule out. One that lies on the table only loses
    /// its outline.
    pub(super) fn blocked_by_total(&self) -> impl Iterator<Item = ObjectId> + '_ {
        (self.tray.iter().copied()).filter(|&slot| self.ruled_out(card(slot)))
    }
}
