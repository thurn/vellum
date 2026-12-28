//! The keyword lines of the abilities that trigger as their permanent dies: persist, undying,
//! modular, soulshift and afterlife (`crate::ability::keywords::dies`), with Oracle's reminder text.

use super::{Ability, Ctx};
use crate::render::Attached;
use crate::render::words::{counted, number};

/// The keyword line of a dies keyword's ability, "Undying (When this creature dies, ...)", or
/// `None` for any other ability. Modular's dies trigger has no line of its own: the line of the
/// replacement before it says both halves ([`super::part_of_keyword`]).
fn dies_keyword(ability: &Ability, reminder: bool, bestow: bool) -> Option<String> {
    let (keyword, text) = if ability.is_persist() {
        (
            "Persist".to_owned(),
            "When this creature dies, if it had no -1/-1 counters on it, return it to the \
             battlefield under its owner's control with a -1/-1 counter on it."
                .to_owned(),
        )
    } else if ability.is_undying() {
        (
            "Undying".to_owned(),
            "When this creature dies, if it had no +1/+1 counters on it, return it to the \
             battlefield under its owner's control with a +1/+1 counter on it."
                .to_owned(),
        )
    } else if let Some(n) = ability.modular_count() {
        let counters = counted(n, "+1/+1 counter", "+1/+1 counters");
        (
            format!("Modular {n}"),
            format!(
                "This creature enters with {counters} on it. When it dies, you may put its \
                 +1/+1 counters on target artifact creature."
            ),
        )
    } else if let Some(n) = ability.afterlife_count() {
        // A face with bestow is not a creature while it is an Aura (CR 702.103b).
        let this = if bestow {
            "this permanent is put into a graveyard from the battlefield"
        } else {
            "this creature dies"
        };
        let tokens = if n == 1 {
            "a 1/1 white and black Spirit creature token with flying".to_owned()
        } else {
            format!(
                "{} 1/1 white and black Spirit creature tokens with flying",
                number(n)
            )
        };
        (
            format!("Afterlife {n}"),
            format!("When {this}, create {tokens}."),
        )
    } else if ability.is_haunt_permanent() {
        (
            "Haunt".to_owned(),
            "When this creature dies, exile it haunting target creature.".to_owned(),
        )
    } else if ability.is_haunt_spell() {
        (
            "Haunt".to_owned(),
            "When this spell card is put into a graveyard after resolving, exile it haunting \
             target creature."
                .to_owned(),
        )
    } else {
        let n = ability.soulshift_count()?;
        (
            format!("Soulshift {n}"),
            format!(
                "When this creature dies, you may return target Spirit card with mana value \
                 {n} or less from your graveyard to your hand."
            ),
        )
    };
    Some(if reminder {
        format!("{keyword} ({text})")
    } else {
        keyword
    })
}

impl Ctx {
    /// [`dies_keyword`] on this face, which says whether it has bestow.
    pub(super) fn dies_line(&mut self, ability: &Ability, reminder: bool) -> Option<String> {
        if let Some(amount) = ability.soulshift_x_amount() {
            let counted = self.amount(*amount);
            let line = format!("{} has soulshift X, where X is {counted}.", self.this);
            return Some(if reminder {
                format!(
                    "{line} (When this creature dies, you may return target Spirit card with mana \
                     value X or less from your graveyard to your hand.)"
                )
            } else {
                line
            });
        }
        let bestow = matches!(self.attached, Attached::Aura { .. });
        dies_keyword(ability, reminder, bestow)
    }
}
