//! Effects that a player may pay to end, as "You may pay {W} to end this effect." says
//! ([`vellum_card::KeywordEffect::MayPayToEnd`]).
//!
//! One instruction starts the changes, a layer change each, all with one timestamp. A later
//! instruction of the same spell or ability adds a mark beside them ([`Payload::RuleBy`]): the rule
//! change that says the cost, and the seat of the player who may pay it. The mark has the source,
//! the timestamp, the duration and the permanent of the changes, so it says which changes to end,
//! and it ends with them when the permanent leaves.
//!
//! Implements: none. The rules offer the special action.

use super::{Affects, ContinuousEffect, Payload};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::rule_changes::{RuleId, RuleKind};
use crate::state::{ObjectRef, State};
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Notes that `player` may pay what `rule` says to end the last layer changes started on
    /// `object`, and says whether there are any.
    ///
    /// # Errors
    ///
    /// When the store is full.
    #[cold]
    #[inline(never)]
    pub fn let_latest_be_ended(
        &mut self,
        object: ObjectRef<L>,
        rule: RuleId,
        player: Seat,
    ) -> Result<bool, Full> {
        let affected = Affects::object(object);
        let latest = (self.effects.entries.iter())
            .filter(|e| e.affected == affected && matches!(e.payload, Payload::Layer(_)))
            .max_by_key(|e| e.timestamp)
            .copied();
        let Some(latest) = latest else {
            return Ok(false);
        };
        // A seat's index is below the most players a game seats.
        #[allow(clippy::cast_possible_truncation)]
        let payload = Payload::RuleBy(rule, player.index() as u32);
        (self.effects.entries).push(ContinuousEffect { payload, ..latest })?;
        self.effects.kinds.0 |= payload.kind();
        Ok(true)
    }

    /// The rule change that says what a player may pay to end the effect that `mark`, an entry of
    /// [`State::effects`], is beside, and the index of that player's seat, if it is such a mark.
    #[inline]
    pub fn ended_for(&self, t: &GameTable, mark: &ContinuousEffect<L>) -> Option<(RuleId, u32)> {
        let Payload::RuleBy(rule, by) = mark.payload else {
            return None;
        };
        t.rules_of(RuleKind::EndedFor)
            .contains(rule)
            .then_some((rule, by))
    }

    /// Ends the changes that `mark` is beside, and the mark (see CR 611.2a): the permanent is what it
    /// would be without them. An effect that the same ability started another time goes on.
    #[cold]
    #[inline(never)]
    pub fn end_marked(&mut self, mark: &ContinuousEffect<L>) {
        let done = self.effects.end(|e| {
            !(e.timestamp == mark.timestamp
                && e.affected == mark.affected
                && e.source == mark.source)
        });
        self.settle_ended(done);
    }

    /// The name of the card whose spell or ability started the effect at `index` of
    /// [`State::effects`].
    pub fn effect_card(&self, t: &GameTable, index: L::Index) -> &'static str {
        t.def(self.effects()[Into::<usize>::into(index)].source)
            .name
    }
}
