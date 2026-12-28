//! Ripple's keyword line ([CR 702.60a]), with Oracle's reminder text.
//!
//! [CR 702.60a]: https://yawgatog.com/resources/magic-rules/#R70260a

use super::Ability;
use crate::render::words::number;

/// "Ripple 4 (When you cast this spell, you may reveal the top four cards of your library. ...)",
/// of the ability [`Ability::ripple`] makes.
pub(super) fn ripple_line(ability: &Ability, reminder: bool) -> Option<String> {
    let n = ability.ripple_count()?;
    Some(if reminder {
        format!(
            "Ripple {n} (When you cast this spell, you may reveal the top {} cards of your \
             library. You may cast spells with the same name as this spell from among those cards \
             without paying their mana costs. Put the rest on the bottom of your library.)",
            number(n)
        )
    } else {
        format!("Ripple {n}")
    })
}
