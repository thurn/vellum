//! What a rollout pays for among the delayed abilities that wait.

use vellum_engine::Layout;
use vellum_engine::card::Trigger;

use super::Policy;

impl<L: Layout> Policy<'_, L> {
    /// The score of paying for the waiting ability at `at`. Stopping one stops something that is
    /// about to happen to this player, once nothing better can use the mana. A paid action
    /// ([`Trigger::paid_action`]) protects what it is about, so it waits for a spell or ability on
    /// the stack that would deal damage to that.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the face that made a waiting ability"
    )]
    pub(super) fn paid_for(&self, at: L::Index) -> i32 {
        let s = self.obs.shown();
        let waiting = &s.delayed()[Into::<usize>::into(at)];
        let face = self.t.def(waiting.of.card).face(waiting.of.face);
        let trigger = waiting.of.ability.of_face(face).trigger();
        if !trigger.is_some_and(Trigger::is_paid_action) {
            return 2;
        }
        if vellum_engine::paid_action_threatened_by_stack(s, self.t, waiting) {
            2
        } else {
            0
        }
    }
}
