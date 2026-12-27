//! Whether the controller cast another spell of a kind, "another" than the object that asks.
//!
//! Implements: none. Reads the trackers of the spells cast (see CR 601.2i).

use vellum_card::{Filter, Objects, Words};
use vellum_kernel::UnsignedNumber as _;

use crate::filter::matches_cast_face;
use crate::layout::Layout;

use super::Scene;

impl<L: Layout> Scene<'_, L> {
    /// [`vellum_card::Condition::CastAnotherOfThisName`]. This spell is one of the casts counted, unless it is a
    /// copy or another player cast it.
    pub(super) fn cast_another_of_this_name(&self) -> bool {
        let (you, card) = (self.you(), self.subject.of.card);
        let own = self.objects(Objects::This).any(|slot| self.was_cast(slot));
        self.s.named_casts(self.t, you, card) > u8::from(own)
    }

    /// [`vellum_card::Condition::CastAnother`]: the spells that `filter` accepted as you cast them this turn,
    /// without this object if it is one of them.
    #[cold]
    #[inline(never)]
    pub(super) fn cast_another(&self, filter: &'static Filter) -> bool {
        let casts = self.s.casts_matching(self.t, filter, self.you()).to_u64();
        casts > u64::from(self.is_among_your_casts(filter))
    }

    /// Whether this object, a spell or a permanent that has just entered, is a spell you cast that
    /// `filter` accepts. It is read as it was cast, not as effects have changed it since. A
    /// permanent that has left is read as it last existed (see
    /// [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the effect uses the
    /// object's last known information."
    fn is_among_your_casts(&self, filter: &Filter) -> bool {
        let (slot, values) = if let Some(source) = self.source() {
            if !self.was_cast(source.slot) {
                return false;
            }
            (source.slot, self.s.copiable(source.slot))
        } else {
            let known = (self.subject.of.source).and_then(|source| self.s.last_known(source));
            let Some(known) = known.filter(|known| known.was_cast()) else {
                return false;
            };
            (known.object().slot, known.copiable)
        };
        let face = self.s.face_as_cast(self.t, slot, values);
        matches_cast_face(filter, face, self.you(), &Words::NONE, 0)
    }
}
