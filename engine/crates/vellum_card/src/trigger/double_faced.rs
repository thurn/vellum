//! Triggers on any double-faced permanent that transforms or enters transformed.

use super::{Subject, Trigger, TriggerEvent};

impl Trigger {
    /// "Whenever [subject] transforms" ([CR 701.27a]): "To transform a permanent, turn it over so
    /// that its other face is up." It triggers on a transform in either direction. A filter is
    /// read of the permanent as it is after it transformed, so "transforms into a Phyrexian" is a
    /// filter that accepts Phyrexians, and Corruption of Towashi's "a permanent you control
    /// transforms" one of the permanents you control. The object is the permanent.
    ///
    /// [CR 701.27a]: https://yawgatog.com/resources/magic-rules/#R70127a
    pub const fn transforms(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Transforms, subject)
    }

    /// "Whenever [subject] enters transformed" ([`TriggerEvent::EntersTransformed`]): a
    /// transforming double-faced card or token enters the battlefield with its back face up. A
    /// modal double-faced card with its back face up is not transformed, and neither is a melded
    /// permanent. The object is the permanent. Corruption of Towashi.
    pub const fn enters_transformed(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::EntersTransformed, subject)
    }
}
