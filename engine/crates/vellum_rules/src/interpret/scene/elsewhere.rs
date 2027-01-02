//! What an expression names that is not simply a permanent where it was: the new object that one
//! became by changing zones, one as it last existed, and an ability on the stack.
//!
//! Implements: none. The parent module declares the rules.

use vellum_card::Objects;

use super::Scene;
use crate::bitboard::Bitboard;
use crate::layout::Layout;
use crate::state::{AbilityTarget, LastKnown, ObjectRef, Zone};

impl<L: Layout> Scene<'_, L> {
    /// What the ability's source was attached to as it left the battlefield, if that is still
    /// the object it was (see CR 608.2h, see CR 400.7).
    #[cold]
    #[inline(never)]
    pub(super) fn departed_attached_to(&self) -> Option<L::Slot> {
        let host = self.s.last_known(self.subject.of.source?)?.attached_to()?;
        self.s.is_present(host).then_some(host.slot)
    }

    /// What each of `objects` is attached to now (see CR 301.5). One that is phased out is
    /// treated as though it doesn't exist (see CR 702.26b), so it has no host.
    #[cold]
    #[inline(never)]
    pub(super) fn hosts_of(&self, objects: Objects) -> Bitboard<L::Slot> {
        self.objects(objects)
            .one_per_stack()
            .fold(Bitboard::EMPTY, |mut hosts, slot| {
                let object = self.s.object(slot);
                if let Some(host) = object.attached_to().filter(|_| !object.is_phased_out()) {
                    hosts.insert(host);
                }
                hosts
            })
    }

    /// "This card" in `zone` ([`Objects::ThisIn`]): the ability's source while it is there, or
    /// the new object it became by moving there ([CR 400.7f]): "It can also find the new object
    /// that each Aura enchanting it became in its owner's graveyard as a result of being put
    /// there as a state-based action for not being attached to a permanent." That is the slot's
    /// next incarnation; a card that has moved again since is a later one and is not found.
    ///
    /// In exile or a graveyard, a merged or melded source is all its cards (see [CR 731.3c]):
    /// "it finds all of those objects."
    ///
    /// [CR 400.7f]: https://yawgatog.com/resources/magic-rules/#R4007f
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    pub(super) fn this_in(&self, zone: Zone) -> Bitboard<L::Slot> {
        self.subject
            .of
            .source
            .map_or(Bitboard::EMPTY, |source| self.found_in(source, zone))
    }

    /// What the ability triggered on, in its owner's `zone` ([`Objects::TriggeredOnIn`]):
    /// the object itself if it is still current there, or else the new object it became by
    /// moving there as the ability triggered ([CR 400.7e]): "Abilities that trigger when an
    /// object moves from one zone to another (for example, “When this Aura is put into a
    /// graveyard from the battlefield”) can find the new object that it became in the zone
    /// it moved to when the ability triggered, if that zone is a public zone." Each move
    /// makes the slot's next incarnation, so the object the move made is the slot's
    /// incarnation after the one the trigger names, if the slot is still in `zone`. A card
    /// that has moved again since is a newer incarnation and is not found. In exile or a
    /// graveyard, a merged or melded permanent is all its cards (see [CR 731.3c]).
    ///
    /// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    pub(super) fn triggered_on_in(&self, zone: Zone) -> Bitboard<L::Slot> {
        self.subject
            .info
            .object
            .map_or(Bitboard::EMPTY, |object| self.found_in(object, zone))
    }

    /// `left` itself if it is current and in `zone`, or the new object it became by moving
    /// there, if that is a public zone and it is still there. In exile or a graveyard, a merged
    /// or melded permanent is every card of it that went there together and is still there,
    /// including cards under a token leader (see [CR 731.3c]).
    ///
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    pub(super) fn found_in(&self, left: ObjectRef<L>, zone: Zone) -> Bitboard<L::Slot> {
        let s = self.s;
        if s.is_current(left) {
            return if s.object(left.slot).zone() == zone {
                Bitboard::single(left.slot) | s.pile_together_in(left, zone)
            } else {
                Bitboard::EMPTY
            };
        }
        let Some(next) = left.incarnation.checked_add(1) else {
            return Bitboard::EMPTY;
        };
        let now = s.object(left.slot);
        let self_in_zone = if zone.is_public() && now.zone() == zone && now.incarnation() == next {
            Bitboard::single(left.slot)
        } else {
            Bitboard::EMPTY
        };
        let became = ObjectRef {
            slot: left.slot,
            incarnation: next,
        };
        self_in_zone | s.pile_together_in(became, zone)
    }

    /// `left`'s own slot alone in `zone` (without expanding a merged or melded pile).
    pub(super) fn found_slot_in(&self, left: ObjectRef<L>, zone: Zone) -> Bitboard<L::Slot> {
        let s = self.s;
        if s.is_current(left) {
            return if s.object(left.slot).zone() == zone {
                Bitboard::single(left.slot)
            } else {
                Bitboard::EMPTY
            };
        }
        let now = s.object(left.slot);
        let became = zone.is_public()
            && now.zone() == zone
            && Some(now.incarnation()) == left.incarnation.checked_add(1);
        if became {
            Bitboard::single(left.slot)
        } else {
            Bitboard::EMPTY
        }
    }

    /// The object `objects` named that is no permanent, as a source of damage: the spell that the
    /// ability triggered on while it is still on the stack ("that spell deals damage", see
    /// CR 120.2b), a card an earlier instruction exiled ("that card deals damage equal to its
    /// power"), or what has left the zone it was in ([`Self::departed`]), the ability's own source
    /// among them ("this creature deals damage equal to its power" once the creature has left).
    #[cold]
    #[inline(never)]
    pub(crate) fn source_elsewhere(&self, objects: Objects) -> Option<ObjectRef<L>> {
        if objects == Objects::TriggeredDealer {
            return self.dealer();
        }
        if objects == Objects::This {
            return self
                .departed_source_row()
                .map(vellum_kernel::last_known::LastKnown::object);
        }
        if objects == Objects::Those {
            return (self
                .objects(objects)
                .one_per_stack()
                .sorted(|card| card)
                .first())
            .filter(|&&card| self.s.object(card).zone() == Zone::Exile)
            .map(|&card| self.s.object_ref(card));
        }
        self.departed(objects).or_else(|| {
            self.triggered_on().filter(|spell| {
                objects == Objects::TriggeredOn && self.s.object(spell.slot).zone() == Zone::Stack
            })
        })
    }

    /// The permanent `objects` named, once it has left the battlefield or phased out (see CR
    /// 702.26b), as a source of damage reads it ([CR 608.2h]): "the effect uses the object's last known information." Only what the
    /// ability triggered on, what granted it and what its source was attached to are kept,
    /// with a target that an instruction of this resolution moved, as "destroy target artifact.
    /// That artifact deals damage" reads (see CR 608.2h).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(crate) fn departed(&self, objects: Objects) -> Option<ObjectRef<L>> {
        if objects == Objects::AttachedTo {
            return self.departed_host().map(LastKnown::object);
        }
        if let Objects::Target(spec) = objects {
            return self.targets(spec).find_map(|(place, target)| {
                (target.as_object()).filter(|&object| {
                    self.registers.noted.contains(place) && !self.s.is_current(object)
                })
            });
        }
        self.subject.info.object.filter(|&object| {
            matches!(
                objects,
                Objects::TriggeredOn
                    | Objects::TriggeringSpellTarget
                    | Objects::Granter
                    | Objects::Carried
            ) && !self.s.is_present(object)
        })
    }

    /// The departed or phased-out source or triggering permanent, for a condition or an instruction
    /// to explore (see CR 608.2h and see [CR 701.44c]).
    ///
    /// [CR 701.44c]: https://yawgatog.com/resources/magic-rules/#R70144c
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_permanent(&self, objects: Objects) -> Option<ObjectRef<L>> {
        if objects == Objects::This {
            return (self.subject.of.source).filter(|&source| !self.s.is_present(source));
        }
        self.departed(objects)
    }

    /// What the ability's source was attached to, as it last existed, once that has left the
    /// battlefield ([`State::departed_host`]).
    pub(super) fn departed_host(&self) -> Option<&LastKnown<L>> {
        self.s.departed_host(self.subject.of.source?)
    }

    /// The abilities on the stack `objects` names, a bit for each place counted from the bottom:
    /// the targets of an ability target that were legal as the resolution began and are still on
    /// the stack. Nothing names an ability but a target. A place past the 64 bits, which only the
    /// unbounded stack of `Large` can reach, is left out rather than wrapped onto a lower place, so
    /// an effect does nothing to it instead of acting on the wrong ability.
    pub(crate) fn abilities(&self, objects: Objects) -> u64 {
        let bit = |place: usize| u32::try_from(place).ok().and_then(|p| 1u64.checked_shl(p));
        if objects == Objects::TriggeredOn {
            return self.triggered_on_ability().and_then(bit).unwrap_or(0);
        }
        let Objects::Target(spec) = objects else {
            return 0;
        };
        let mut places = 0;
        for (_, target) in self.targets(spec) {
            if let Some(AbilityTarget::At(place)) = target.as_ability() {
                places |= bit(place).unwrap_or(0);
            }
        }
        places
    }

    /// The place on the stack of the ability the trigger recorded, as a ward trigger records
    /// the ability that targeted ([`vellum_kernel::TriggerInfo::stack_entry`]), while it is
    /// still there.
    pub(crate) fn triggered_on_ability(&self) -> Option<usize> {
        match self.subject.info.stack_entry()? {
            AbilityTarget::At(place) => Some(place),
            AbilityTarget::Gone => None,
        }
    }
}
