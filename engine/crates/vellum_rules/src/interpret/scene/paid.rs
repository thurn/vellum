//! Whether a spell or entering permanent paid a given [`CastingKind`], and whether it was this turn.
//!
//! Implements: none. Reads recorded casting options on the stack and on entering permanents.

use vellum_card::{CastingKind, Objects};
use vellum_kernel::memos::ObjectMarks;

use super::Scene;
use crate::layout::Layout;
use crate::stack::trigger::entered_with;
use crate::state::{LastKnown, Tracker};

impl<L: Layout> Scene<'_, L> {
    /// Whether the spell was cast with this kind of cost, or the permanent's spell was
    /// (see [CR 702.33d](https://yawgatog.com/resources/magic-rules/#R70233d)): "If a spell's
    /// controller declares the intention to pay any of that spell's kicker costs, that spell
    /// has been 'kicked.'" A trigger of the spell being cast keeps what its source paid,
    /// even after the spell leaves the stack. A permanent remembers each kind its spell paid
    /// ([`entered_with`]); none is overloaded, as only an instant or sorcery has overload
    /// (see [CR 702.96a](https://yawgatog.com/resources/magic-rules/#R70296a)).
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the casting options printed on the face the spell was cast as"
    )]
    pub(super) fn paid(&self, kind: CastingKind) -> bool {
        if let Some(costs) = self.costs {
            let face = self.t.def(self.subject.of.card).face(self.subject.of.face);
            return costs.kinds(face, self.t.keyed_grants()).contains(kind);
        }
        if let Some(paid) = self.subject.of.controller.cast_costs() {
            if kind == CastingKind::Replicate {
                return self.subject.info.replicate_paid();
            }
            if vellum_card::CastingKinds::NONE.with(kind).has_second_byte() {
                return self.spell_paid(kind);
            }
            return paid.contains(kind);
        }
        if self
            .subject
            .of
            .source
            .is_some_and(|source| self.s.spell(source).is_some())
        {
            return self.spell_paid(kind);
        }
        kind != CastingKind::Overload && entered_with(self.s, self.subject, kind)
    }

    /// Whether there is such an object as `names` says and each is a permanent that entered this turn.
    /// A permanent is tracked from the turn it enters to that turn's end, in a game with a card that
    /// asks (`vellum_kernel`'s `Capability::EnteredThisTurn`). Of the ability's own source, once it has
    /// left, its last-known row says it (see CR 608.2h), which is kept of each permanent that entered
    /// this turn.
    pub(super) fn entered_this_turn(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        if objects.is_empty()
            && names == Objects::This
            && let Some(source) = self.subject.of.source
        {
            return (self.s.last_known(source)).is_some_and(LastKnown::entered_this_turn);
        }
        !objects.is_empty() && objects.all(|slot| self.s.tracked(Tracker::EnteredThisTurn, slot))
    }

    /// Whether the ability's source came under its controller's control this turn. Of a source that
    /// has left, its last-known row says it (see CR 608.2h): "the effect uses the object's last
    /// known information." One without a row had not.
    pub(super) fn came_under_control_this_turn(&self) -> bool {
        if let Some(source) = self.departed_permanent(Objects::This) {
            return (self.s.last_known(source))
                .is_some_and(LastKnown::came_under_control_this_turn);
        }
        (self.objects(Objects::This).sole())
            .is_some_and(|slot| self.s.came_under_control_this_turn(slot))
    }

    /// Whether each of `names` had a counter put on it this turn
    /// ([`vellum_card::Condition::ReceivedCounterThisTurn`]), which its mark says.
    #[cold]
    #[inline(never)]
    pub(super) fn received_counter(&self, names: Objects) -> bool {
        let objects = self.objects(names);
        !objects.is_empty()
            && objects.all(|slot| self.s.marks(slot).contains(ObjectMarks::COUNTERS_PUT))
    }

    /// Whether the source, a spell still on the stack, was cast with this kind of cost: for a
    /// spell's own static ability on the stack, or a cast trigger's additional kind after the
    /// first byte of [`vellum_card::CastingKinds`], as "if it was bargained". A spell that has
    /// left the stack paid none.
    #[cold]
    #[inline(never)]
    #[allow(
        clippy::disallowed_methods,
        reason = "reads the casting options printed on the face the spell was cast as"
    )]
    fn spell_paid(&self, kind: CastingKind) -> bool {
        let entry = (self.subject.of.source)
            .and_then(|source| self.s.spell(source))
            .and_then(|spell| self.s.spell_entry(spell));
        entry.is_some_and(|entry| {
            let face = self.t.def(entry.card()).face(entry.face());
            entry
                .costs()
                .kinds(face, self.t.keyed_grants())
                .contains(kind)
        })
    }
}
