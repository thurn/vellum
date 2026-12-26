//! What a permanent's ability reads of the colors of mana spent to cast it.

use super::Ability;
use crate::{Amount, Node, Subject, TriggerEvent};

impl Ability {
    /// Whether it counts the colors of mana spent to cast its permanent as the permanent enters
    /// ([`Amount::ColorsSpent`]): a replacement of its entering, as "enters with two +1/+1
    /// counters on it for each color of mana spent to cast it" is, or its "when this enters"
    /// trigger. A permanent that enters as a copy has the ability of what it copies, so a game
    /// with one remembers the colors spent on every permanent spell.
    pub fn counts_colors_as_it_enters(&self) -> bool {
        let enters = self.replacement().is_some()
            || self.trigger().is_some_and(|trigger| {
                matches!(trigger.event, TriggerEvent::Enters)
                    && matches!(trigger.subject, Subject::This)
            });
        let mut counts = false;
        if enters {
            self.walk(&mut |node| {
                counts |= matches!(node, Node::Amount(Amount::ColorsSpent));
            });
        }
        counts
    }
}
