//! What a permanent's ability reads of how it was cast: the colors of mana spent, and how often it
//! was kicked.

use super::Ability;
use crate::{Amount, Node, PaidAmount, Rewrite, Subject, TriggerEvent};

impl Ability {
    /// Whether it counts the colors of mana spent to cast its permanent as the permanent enters
    /// ([`PaidAmount::ColorsSpent`] or [`Rewrite::Sunburst`]): a replacement of its entering, as
    /// sunburst and "enters with two +1/+1 counters on it for each color of mana spent to cast
    /// it" are, or its "when this enters" trigger. A permanent that enters as a copy has the ability of what it copies, so a game
    /// with one remembers the colors spent on every permanent spell.
    pub fn counts_colors_as_it_enters(&self) -> bool {
        let sunburst = self.replacement().map(|r| r.rewrite) == Some(Rewrite::Sunburst);
        let mut counts = sunburst;
        if self.replacement().is_some() || self.triggers_as_it_enters() {
            self.walk(&mut |node| {
                counts |= matches!(node, Node::Amount(Amount::Paid(PaidAmount::ColorsSpent)));
            });
        }
        counts
    }

    /// Whether it is a "when this enters" trigger that counts the times its permanent was kicked,
    /// or its squad cost was paid ([`PaidAmount::TimesKicked`]). It keeps the number as it triggers,
    /// for a permanent that has left before it resolves.
    pub fn counts_kicks_as_it_enters(&self) -> bool {
        let mut counts = false;
        if self.triggers_as_it_enters() {
            self.walk(&mut |node| {
                counts |= matches!(node, Node::Amount(Amount::Paid(PaidAmount::TimesKicked)));
            });
        }
        counts
    }

    /// Whether it is a "when this enters" trigger that reads the toughness of the creature
    /// sacrificed for its permanent's emerge cost ([`PaidAmount::EmergeToughness`]). It keeps the
    /// number as it triggers, for a permanent that has left before it resolves.
    pub fn reads_emerge_toughness_as_it_enters(&self) -> bool {
        let mut reads = false;
        if self.triggers_as_it_enters() {
            self.walk(&mut |node| {
                reads |= matches!(
                    node,
                    Node::Amount(Amount::Paid(PaidAmount::EmergeToughness))
                );
            });
        }
        reads
    }

    /// Whether it triggers when its own permanent enters.
    fn triggers_as_it_enters(&self) -> bool {
        self.trigger().is_some_and(|trigger| {
            matches!(trigger.event, TriggerEvent::Enters)
                && matches!(trigger.subject, Subject::This)
        })
    }

    /// Whether this replacement has a permanent enter as a copy of another object, so that
    /// the permanent has that object's abilities, which may read what was spent on the spell
    /// that became it though that spell's own face does not.
    pub fn copies_as_it_enters(&self) -> bool {
        self.replacement().is_some_and(|replacement| {
            matches!(
                replacement.rewrite,
                Rewrite::EnterAsCopy { .. }
                    | Rewrite::EnterAsCopyWithCounter { .. }
                    | Rewrite::EnterAsCopyGaining { .. }
                    | Rewrite::EnterAsCopyThenGain { .. }
                    | Rewrite::EnterAsCopyWithCounters { .. }
                    | Rewrite::CopyOneExilePair { .. }
                    | Rewrite::EnterAsCopyWithCopiedCounters { .. }
            )
        })
    }
}
