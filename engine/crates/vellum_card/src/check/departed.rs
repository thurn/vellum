//! What an effect may ask about the permanent that its ability triggered on after an earlier
//! instruction has moved that permanent.
//!
//! Implements: none. `vellum_rules`' `Scene` reads the last known information.

use crate::trigger::{Trigger, TriggerEvent};

/// Whether the power and toughness of what `trigger` is about are read as it last existed on the
/// battlefield, once it has left ([CR 608.2h]): "if it's no longer in that zone ... the effect uses
/// the object's last known information." Only a permanent keeps them so, and these events are about one permanent.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) const fn keeps_stats(trigger: Option<&Trigger>) -> bool {
    matches!(
        trigger,
        Some(Trigger {
            event: TriggerEvent::Enters
                | TriggerEvent::Attacks
                | TriggerEvent::Blocks { .. }
                | TriggerEvent::BecomesBlocked { .. }
                | TriggerEvent::BecomesBlockedByAtLeast(_)
                | TriggerEvent::BlocksOrBecomesBlocked { .. },
            batched: false,
            ..
        })
    )
}

/// Whether what `trigger` is about is a spell, whose mana value is read as it last existed on the
/// stack once an instruction has countered or moved it, with the X it was cast for ([CR 608.2h]):
/// "if it's no longer in that zone ... the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) const fn keeps_spell(trigger: Option<&Trigger>) -> bool {
    matches!(
        trigger,
        Some(Trigger {
            event: TriggerEvent::Casts,
            batched: false,
            ..
        })
    )
}
