//! Documentation for the rule changes that stop abilities from triggering, or triggered abilities
//! from doing something ([`super::Governed`]).
//!
//! # `EnteringCausesNoTriggers`
//!
//! Permanents entering cause no triggers.
//!
//! "Artifacts and creatures entering don't cause abilities to trigger." Check the filter for the
//! rule's controller against "all permanents on the battlefield (including the newcomers)"
//! ([CR 603.6a]). This includes its own entry, whoever controls the trigger. Static abilities
//! such as "as this enters" ([CR 603.6d]) and triggers caused by playing a land still work. Made
//! with [`When::AsUsual`] for "you".
//!
//! # `DyingCausesNoTriggers`
//!
//! Creatures dying cause no triggers.
//!
//! "Creatures dying don't cause abilities to trigger." For leaves-the-battlefield abilities
//! (see CR 603.6c), check the filter before the permanent dies. As [CR 603.10a] says,
//! "Some zone-change triggers look back in time."
//!
//! # `EnteringCausesNoTriggersOf`
//!
//! "Permanents entering don't cause abilities of permanents your opponents control to trigger.":
//! [`Governed::EnteringCausesNoTriggers`] for the abilities of the permanents that `sources`
//! accepts alone, read for "you" of the permanent with the ability. Elesh Norn.
//!
//! # `ProtectTokensFromOwnTriggers`
//!
//! "Triggered abilities you control can't cause you to sacrifice or exile creature tokens you
//! control." ([CR 101.2]): "When a rule or effect allows or directs something to happen, and another
//! effect states that it can't happen, the "can't" effect takes precedence." The ability still
//! triggers and does the rest of what it says, and the tokens stay. A delayed triggered ability is
//! one of the player who controlled the spell or ability that created it ([CR 603.7d],
//! [CR 603.7e]). A sacrifice
//! that a trigger offers ("you may sacrifice a creature. If you do ...") is caused by it too, so the
//! tokens are not among the choices. Spells, activated abilities, the costs of both, and what
//! opponents control still take the tokens. Made with [`When::AsUsual`] for "you". The Master,
//! Multiplied.
//!
//! [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
//! [CR 603.7d]: https://yawgatog.com/resources/magic-rules/#R6037d
//! [CR 603.7e]: https://yawgatog.com/resources/magic-rules/#R6037e
//! [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
//! [CR 603.6d]: https://yawgatog.com/resources/magic-rules/#R6036d
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a

#[cfg(doc)]
use super::{Governed, When};
