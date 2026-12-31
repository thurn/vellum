//! Constructors of the triggers on blocking and becoming blocked.

use super::{Subject, Trigger, TriggerEvent};
use crate::filter::Filter;

impl Trigger {
    /// "Whenever this creature blocks a [filter] creature", once for each such attacker
    /// ([`TriggerEvent::Blocks`]), as on Skystinger.
    pub const fn blocks_a(what: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::Blocks { what: Some(what) }, Subject::This)
    }

    /// "Whenever this creature becomes blocked by a [filter] creature", once for each such
    /// blocker ([`TriggerEvent::BecomesBlocked`]), as on Acolyte of the Inferno and Gloom Sower.
    pub const fn becomes_blocked_by(by: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::BecomesBlocked { by: Some(by) }, Subject::This)
    }

    /// "Whenever [subject] becomes blocked by one or more [filter] creatures", once however many
    /// of its blockers the filter accepts ([CR 603.2c]): "An ability triggers only once each time
    /// its trigger event occurs." The creature that became blocked is the trigger's object, which
    /// effects name as [`crate::Objects::TriggeredOn`]. The subject is this creature or the one
    /// this is attached to. Hedron Blade.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn becomes_blocked_by_one_or_more(subject: Subject, by: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::BecomesBlocked { by: Some(by) }, subject).batched()
    }

    /// "Whenever this creature blocks one or more [filter] creatures", once however many of the
    /// attackers it blocks the filter accepts ([CR 603.2c]): "An ability triggers only once each
    /// time its trigger event occurs." The attackers are read as blockers are declared. Rashka
    /// the Slayer.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn blocks_one_or_more(what: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::Blocks { what: Some(what) }, Subject::This).batched()
    }

    /// "Whenever this creature blocks or becomes blocked by a [filter] creature", once for each
    /// such opposing creature ([`TriggerEvent::BlocksOrBecomesBlocked`]), as on Abomination
    /// and Ashmouth Hound.
    pub const fn blocks_or_becomes_blocked_by(by: &'static Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::BlocksOrBecomesBlocked { by: Some(by) },
            Subject::This,
        )
    }

    /// "Whenever this creature blocks or becomes blocked by one or more matching creatures",
    /// once for them all ([CR 603.2c]). Amphibious Kavu.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn blocks_or_becomes_blocked_by_one_or_more_of(
        subject: Subject,
        by: &'static Filter,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::BlocksOrBecomesBlocked { by: Some(by) },
            subject,
        )
        .batched()
    }

    /// "Whenever [subject] blocks or becomes blocked by one or more creatures", once for them all
    /// ([`TriggerEvent::BlocksOrBecomesBlockedOnce`]), as on Godsend.
    pub const fn blocks_or_becomes_blocked_by_one_or_more(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BlocksOrBecomesBlockedOnce, subject)
    }

    /// "Whenever one or more [subject] block", once for each declaration of blockers
    /// ([CR 603.2c](https://yawgatog.com/resources/magic-rules/#R6032c)): "An ability triggers
    /// only once each time its trigger event occurs." It names no creature. Tide of War.
    pub const fn one_or_more_block(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Blocks { what: None }, subject).batched()
    }
}
