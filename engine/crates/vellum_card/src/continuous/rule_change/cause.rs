//! What makes a triggered ability trigger, for the rule changes that ask.

/// What must have caused a triggered ability to trigger for [`super::Governed::TriggersAgain`] to have
/// it trigger an additional time.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TriggerCause {
    /// Whatever caused it: "if a triggered ability of an Ally you control triggers".
    Any,
    /// "If a permanent entering the battlefield causes a triggered ability of a permanent you
    /// control to trigger": any player's permanent, the one with the ability and the one that
    /// says this included, since an entering permanent's abilities are checked as it enters
    /// ([CR 603.6a]): "all permanents on the battlefield (including the newcomers) are checked
    /// for any enters-the-battlefield triggers that match the event." Playing a land, creating
    /// a token and a permanent transforming are other events, though a permanent may enter
    /// with them.
    ///
    /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
    PermanentEntering,
}
