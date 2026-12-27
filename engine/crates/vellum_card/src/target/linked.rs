//! "Up to one target creature that player or that planeswalker's controller controls": an
//! optional target tied to who controls an earlier one.

use super::TargetSpec;

impl TargetSpec {
    /// The same spec for "[target] that player or that planeswalker's controller controls" after
    /// "target player or planeswalker": only permanents controlled by the player chosen for the
    /// earlier spec at `spec`, or by the controller of the permanent chosen for it. Unlike
    /// [`TargetSpec::controlled_by_target`], which says "another target", the earlier target may be
    /// chosen again ([CR 115.3]): "If the spell or ability uses the word “target” in multiple
    /// places, the same object or player can be chosen once for each instance of the word
    /// “target” (as long as it fits the targeting criteria)." So a planeswalker that is also a
    /// creature may be both. The spec must be optional ([`TargetSpec::up_to_one`]), so the earlier
    /// target may be one that leaves it no choice. Chandra, Pyromaster and Soul of Shandalar.
    ///
    /// [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
    #[must_use]
    pub const fn controlled_with_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            controlled_by_target: Some(spec),
            ..self
        }
    }
}
