//! What an effect names as a target without affecting it.
//!
//! Implements: none. The module that checks targets declares the rule (see CR 608.2b).

use vellum_card::Objects;
use vellum_kernel::reference::Current;

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::placed;

impl<L: Layout> Scene<'_, L> {
    /// [`Scene::objects`], except that a target is named though it is illegal by now, as long as
    /// it is still the object that was targeted (see CR 400.7). It is for an effect on something
    /// else that says which object it is about, as "Another target creature blocks it" does. What
    /// is asked is only which object that is, and the effect does nothing to it (see [CR 608.2b]):
    /// "Illegal targets, if any, won't be affected by parts of a resolving spell's effect for
    /// which they're illegal. Other parts of the effect for which those targets are not illegal may
    /// still affect them."
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[cold]
    #[inline(never)]
    pub(crate) fn objects_or_illegal_targets(&self, objects: Objects) -> Bitboard<L::Slot> {
        let Objects::Target(spec) = objects else {
            return self.objects(objects);
        };
        placed(self.targets)
            .filter(|(_, target)| target.spec() == spec)
            .filter_map(|(_, target)| self.s.current(target.as_object()?))
            .map(|object: Current<_>| object.reference().slot)
            .collect()
    }
}
