//! Documentation for the rule changes that stop abilities from triggering ([`super::Governed`]).
//!
//! # `EnteringCausesNoTriggers`
//!
//! "Artifacts and creatures entering don't cause abilities to trigger." Check the filter for the
//! rule's controller against "all permanents on the battlefield (including the newcomers)"
//! ([CR 603.6a]). This includes its own entry, whoever controls the trigger. Static abilities
//! such as "as this enters" ([CR 603.6d]) and triggers caused by playing a land still work. Made
//! with [`When::AsUsual`] for "you".
//!
//! # `DyingCausesNoTriggers`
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
//! [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
//! [CR 603.6d]: https://yawgatog.com/resources/magic-rules/#R6036d
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a

#[cfg(doc)]
use super::{Governed, When};
