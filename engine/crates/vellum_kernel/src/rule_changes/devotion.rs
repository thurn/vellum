//! Extra devotion from static abilities ([`vellum_card::Governed::ExtraDevotion`]).
//!
//! Implements: none. Reads rule changes that increase a player's devotion.

use vellum_card::Governed;

use super::Rules;
use crate::definition::Definition;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

impl<L: Layout> State<L> {
    /// Extra devotion to any color or combination of colors that `slot` grants to `for_player`
    /// while controlled by `controller` (see CR 700.5, see CR 700.5a: evaluated after copy,
    /// control, and text-change effects, before layer 6 ability-removing effects).
    #[cold]
    #[inline(never)]
    pub fn extra_devotion_from(
        &self,
        t: &GameTable,
        slot: L::Slot,
        of_kind: Rules,
        controller: Seat,
        for_player: Seat,
    ) -> usize {
        let mut own = self.definition(slot).rules(t);
        if t.can(Capability::Merges) {
            for (card, face) in self.merged_faces_now(t, slot) {
                own = own.union(Definition::<L>::of_face(card, face).rules(t));
            }
        }
        let made = own.common(of_kind);
        if made.is_empty() {
            return 0;
        }
        let mult = usize::try_from(self.multiplicity(slot)).unwrap_or(usize::MAX);
        let mut bonus = 0usize;
        for id in made.iter() {
            let rule = t.rule(id);
            if let Governed::ExtraDevotion(extra) = rule.what
                && crate::filter::is_for(&rule.players, for_player, controller)
            {
                let each = usize::try_from(extra).unwrap_or(usize::MAX);
                bonus = bonus.saturating_add(each.saturating_mul(mult));
            }
        }
        bonus
    }

    /// Total extra devotion granted to `you` by all permanents on the battlefield.
    #[cold]
    #[inline(never)]
    pub fn extra_devotion_of(&self, t: &GameTable, you: Seat, of_kind: Rules) -> usize {
        self.battlefield().iter().fold(0, |acc, &slot| {
            acc.saturating_add(self.extra_devotion_from(
                t,
                slot,
                of_kind,
                self.controller(slot),
                you,
            ))
        })
    }
}
