//! Whether a player won a clash (`Condition::WonClash`).
//!
//! Implements: none. Reads what `interpret::keyword::clash` recorded.

use vellum_card::{Act, TriggerEvent};
use vellum_kernel::Number as _;

use crate::layout::Layout;

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// Whether "you win" after "clash with an opponent": what the instruction before did. In an
    /// ability that triggered on a clash ([`Act::Clashes`]) it is instead what the trigger recorded
    /// of the player who clashed, since the ability has no clash of its own and its other
    /// instructions come first: "tap target creature an opponent controls. If you won, ...".
    #[cold]
    #[inline(never)]
    pub(super) fn won_clash(&self) -> bool {
        let trigger = crate::stack::trigger::ability(self.t, &self.subject.of).trigger();
        let on_a_clash = trigger.is_some_and(
            |trigger| matches!(trigger.event, TriggerEvent::Acts(acts) if acts.has(Act::Clashes)),
        );
        if on_a_clash {
            !self.subject.info.amount.is_zero()
        } else {
            self.registers.outcome.did
        }
    }
}
