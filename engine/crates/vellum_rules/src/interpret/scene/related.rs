//! What an effect names by another object: what a target was attached to or hosted
//! ([`vellum_card::Objects::WasAttachedToTarget`], [`vellum_card::Objects::HostOfTarget`]),
//! and the other of the cards exiled with a permanent
//! ([`vellum_card::Objects::OtherExiledWithThis`]).
//!
//! Implements: none. The parent module declares the rules.

use vellum_card::{Objects, SpecIx};
use vellum_kernel::filter::same_name;

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::Zone;

impl<L: Layout> Scene<'_, L> {
    /// The permanents that were attached to the `spec` targets. One that left remembered on
    /// each of them what they were attached to (see CR 608.2h); one that stayed, as an
    /// indestructible permanent does, names what is attached to it now.
    #[cold]
    #[inline(never)]
    pub(super) fn attached_to_target(&self, spec: SpecIx) -> Bitboard<L::Slot> {
        let s = self.s;
        let mut attached = Bitboard::EMPTY;
        for (_, target) in self.targets(spec) {
            let Some(object) = target.as_object() else {
                continue;
            };
            attached |= s.linked(vellum_kernel::memos::LinkKind::WasAttachedTo, object);
            if s.current(object).is_some() {
                let host = object.slot;
                attached |= (s.permanents().slots())
                    .filter(|slot| s.object(slot).attached_to() == Some(host));
            }
        }
        attached & s.permanents().slots()
    }

    /// What the `spec` targets are attached to. A target that left the battlefield is read as
    /// it was last known (see CR 608.2h), and its host only while that is still the same
    /// object (see CR 400.7).
    #[cold]
    #[inline(never)]
    pub(super) fn host_of_target(&self, spec: SpecIx) -> Bitboard<L::Slot> {
        let s = self.s;
        let mut hosts = Bitboard::EMPTY;
        for (_, target) in self.targets(spec) {
            let current = target.as_object().and_then(|object| s.current(object));
            if let Some(object) = current {
                let slot = object.reference().slot;
                if let Some(host) = s.object(slot).attached_to() {
                    hosts.insert(host);
                }
            }
        }
        for known in self.moved(Objects::Target(spec)) {
            if let Some(host) = known.host.and_then(|host| s.current(host)) {
                hosts.insert(host.reference().slot);
            }
        }
        hosts & s.in_zone(Zone::Battlefield)
    }

    /// "The other" of the cards exiled with the source: all of them but one that has the name
    /// of the card the trigger event was about. Nothing unless one has it. The name is read
    /// of that card wherever it is now, so a spell that was countered still has it.
    #[cold]
    #[inline(never)]
    pub(super) fn other_exiled_with_this(&self) -> Bitboard<L::Slot> {
        let Some(cast) = self.subject.info.object else {
            return Bitboard::EMPTY;
        };
        let (s, t) = (self.s, self.t);
        let mut others = self.objects(Objects::ExiledWithThis);
        let names = s.names_of(t, cast.slot);
        let namesakes = others.filter(|card| same_name(names, s.names_of(t, card)));
        let Some(namesake) = namesakes
            .one_per_stack()
            .fold(None, |first, card| first.or(Some(card)))
        else {
            return Bitboard::EMPTY;
        };
        others.remove(namesake);
        others
    }
}
