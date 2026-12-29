//! Reading effect data's expressions against a game: which objects, which players, how many
//! and whether.
//!
//! A [`Scene`] is what an expression is read against: the game, the spell or ability whose
//! effect it is, and what that resolution has done so far ([`Registers`]). Reading changes
//! nothing, so the same reader serves an ability as it triggers, where there is no
//! resolution yet, and as it resolves.
//!
//! Implements: CR 107.1a, CR 107.1b, CR 400.7e, CR 400.7f, CR 608.2h

mod amounts;
mod attacked;
mod blocks;
pub(crate) use amounts::{known_mana_value, returned_mana_value};
mod carried;
mod conditions;
mod discarded;
mod earlier;
mod named_targets;
mod outcome;
pub(crate) use outcome::Outcome;
pub(crate) mod distinct;
mod paid;
mod players;
pub(crate) use players::static_players_against;
mod registers;
mod related;
mod rounding;
pub(crate) use registers::Registers;
mod sacrificed;
mod target_and_creatures;
mod was_any;
pub(crate) use sacrificed::Sacrificed;

use vellum_card::{
    CastingKind, Colors, Objects, Players, SpecIx, Subject, TriggerEvent, Types, Words,
};
use vellum_kernel::Number as _;
use vellum_kernel::filter::Names;
use vellum_kernel::memos::{LinkKind, ObjectMarks};
use vellum_kernel::reference::Current;

use crate::bitboard::Bitboard;
use crate::card::Castings;
use crate::casting;
use crate::filter::{Evaluate, Filter};
use crate::ids::Seat;
use crate::layout::{Layout, TargetRow};
use crate::objects::linked;
use crate::query::Copiable;
use crate::state::{
    AbilityTarget, CountersHeld, LastKnown, ObjectRef, PendingTrigger, State, Target, TargetPlace,
    Zone, ZoneKey, placed,
};
use crate::table::GameTable;
use vellum_card::OneAtATime;

/// What the effect still knows of a target it has moved
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer in
/// that zone, or if the effect has moved it from a public zone to a hidden zone, the effect
/// uses the object's last known information."
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub(crate) struct Known<L: Layout> {
    pub(crate) damaged: bool,
    /// Whether it was an attacking creature ("if it was attacking").
    pub(crate) attacking: bool,
    pub(crate) controller: Seat,
    /// Its owner, whom a card that has gone to a shared library or graveyard no longer has.
    pub(crate) owner: Option<Seat>,
    /// Its copiable values (see [CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)),
    /// which a copy of it made after it left has.
    pub(crate) copiable: Option<Copiable<L>>,
    /// The name an effect had set for it ([`State::name_set`]), which is no copiable value.
    pub(crate) name_set: Option<&'static str>,
    pub(crate) power: L::Pt,
    pub(crate) toughness: L::Pt,
    pub(crate) colors: Colors,
    /// Its card types, those an effect gave it included.
    pub(crate) types: Types,
    pub(crate) mana_value: u32,
    /// The mana spent to cast it, as last known (see CR 608.2h).
    pub(crate) mana_spent: u32,
    pub(crate) counters: CountersHeld<L>,
    /// What it was attached to.
    pub(crate) host: Option<ObjectRef<L>>,
    /// What it remembers that a copy of it made after it left has.
    pub(crate) inherited: vellum_kernel::memos::Inherited<L>,
}

impl<L: Layout> Known<L> {
    /// The names it had, as [`State::names_of`] reads them of an object that has not moved: the
    /// one an effect set, which was then its only one (see CR 612.8), or else those among its
    /// copiable values.
    pub(crate) fn names(&self, t: &GameTable) -> Names {
        match (self.name_set, self.copiable) {
            (Some(name), _) => [Some(name), None],
            (None, Some(copiable)) => copiable.names(t),
            (None, None) => [None, None],
        }
    }
}

/// What an expression is read against.
pub struct Scene<'s, L: Layout> {
    pub(crate) s: &'s State<L>,
    pub(crate) t: &'s GameTable,
    /// The ability, as the trigger it would be: its source, card, controller and what it
    /// triggered on. A spell's is its card.
    pub(crate) subject: &'s PendingTrigger<L>,
    /// A spell's casting options paid; `None` for an ability.
    pub(crate) costs: Option<Castings>,
    /// The announced value of X.
    pub(crate) x: L::Count,
    pub(crate) targets: &'s [Target<L>],
    pub(crate) registers: &'s Registers<L>,
    /// Which text changes of the object the spell or ability is printed on its color words
    /// and subtypes are read through, as a [`crate::state::StackEntry::words`] names them:
    /// `READ_NOW` for a spell or for an ability not on the stack, its source's as they are now;
    /// for an ability on the stack, its source's as it went there ([`State::words_by`]).
    /// Read only where a word is.
    pub(crate) words: u8,
    pub(crate) direct_words: Option<Words>,
}

impl<L: Layout> Scene<'_, L> {
    pub(crate) fn you(&self) -> Seat {
        self.subject.of.controller.seat()
    }

    fn taker(&self) -> Seat {
        self.registers.that_player.unwrap_or_else(|| self.you())
    }

    fn controller_now(&self, slot: L::Slot) -> Seat {
        self.s
            .controller_or_owner(slot)
            .unwrap_or_else(|| self.taker())
    }

    /// The slots of those of `kept` that are still the objects they were (see CR 400.7).
    fn still_there(&self, kept: &[ObjectRef<L>]) -> Bitboard<L::Slot> {
        kept.iter()
            .filter_map(|&object| self.s.current(object))
            .map(|object| object.reference().slot)
            .collect()
    }

    /// The ability's source if it is still the object it was (see CR 400.7): a source that
    /// has changed zones since is a new object, which "this" no longer names.
    pub(crate) fn source(&self) -> Option<ObjectRef<L>> {
        let source = self.subject.of.source?;
        self.s.current(source).map(Current::reference)
    }

    /// The card of a craft ability's source, which the ability's cost exiled (see
    /// [CR 400.7j](https://yawgatog.com/resources/magic-rules/#R4007j)): "If the cost of a
    /// spell or ability causes an object to move to a public zone, that spell or ability’s
    /// effects can find that object." Only craft links a card to the object it was itself
    /// ([`State::crafted_from`]), so no other ability's "this" finds its source this way.
    #[cold]
    #[inline(never)]
    fn crafted(&self) -> Bitboard<L::Slot> {
        let Some(source) = self.subject.of.source else {
            return Bitboard::EMPTY;
        };
        match self.s.crafted_from(source.slot) {
            Some(link) if link.is(source) => Bitboard::single(source.slot),
            _ => Bitboard::EMPTY,
        }
    }

    /// The copiable values of the source that has left the battlefield
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer
    /// in that zone ... the effect uses the object's last known information."
    pub(crate) fn departed_source_copiable(&self) -> Option<Copiable<L>> {
        self.s
            .last_known(self.subject.of.source?)
            .map(|row| row.copiable)
    }

    /// The object an activated ability's cost chose, where its effect reads what the cost took
    /// ([`vellum_card::Objects::Paid`]). An activated ability triggered on nothing, so its
    /// subject carries that object where a trigger's would be (`Run::new`); the card table
    /// lets only an activated ability name what its cost took.
    pub(crate) fn paid_object(&self) -> Option<ObjectRef<L>> {
        self.subject.info.object
    }

    /// What the ability triggered on, or the object a delayed ability carries, if it is still
    /// the object it was (see CR 400.7).
    fn triggered_on(&self) -> Option<ObjectRef<L>> {
        let object = self.subject.info.object?;
        self.s.current(object).map(Current::reference)
    }

    /// "That card" of "when enchanted creature dies", or of a delayed "when target creature dies
    /// this turn": the card the creature became in the graveyard (see [CR 400.7e]): "Abilities
    /// that trigger when an object moves from one zone to another ... can find the new object
    /// that it became in the zone it moved to when the ability triggered, if that zone is a
    /// public zone."
    ///
    /// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
    #[cold]
    #[inline(never)]
    fn died_watched(&self) -> Bitboard<L::Slot> {
        let ability = crate::stack::trigger::ability(self.t, &self.subject.of);
        let watched_dies = ability
            .trigger()
            .is_some_and(|trigger| match trigger.subject {
                Subject::AttachedTo => trigger.event == TriggerEvent::Dies,
                Subject::Carried(_) => {
                    trigger.event == TriggerEvent::Dies
                        || trigger.event.to_graveyard_from_battlefield()
                }
                Subject::This
                | Subject::A(_)
                | Subject::Another(_)
                | Subject::AttackingYouOrYourPlaneswalkers
                | Subject::ThisOr(_) => false,
            });
        (self.subject.info.object.filter(|_| watched_dies))
            .map_or(Bitboard::EMPTY, |host| self.found_in(host, Zone::Graveyard))
    }

    /// What the ability's source was attached to as it left the battlefield, if that is still
    /// the object it was (see CR 608.2h, see CR 400.7).
    #[cold]
    #[inline(never)]
    fn departed_attached_to(&self) -> Option<L::Slot> {
        let host = self.s.last_known(self.subject.of.source?)?.attached_to()?;
        self.s.current(host).map(|host| host.reference().slot)
    }

    /// What each of `objects` is attached to now (see CR 301.5). One that is phased out is
    /// treated as though it doesn't exist (see CR 702.26b), so it has no host.
    #[cold]
    #[inline(never)]
    fn hosts_of(&self, objects: Objects) -> Bitboard<L::Slot> {
        self.objects(objects)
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
    /// In exile, a merged or melded source is all its cards (see [CR 731.3c]): "it finds all of
    /// those objects."
    ///
    /// [CR 400.7f]: https://yawgatog.com/resources/magic-rules/#R4007f
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    fn this_in(&self, zone: Zone) -> Bitboard<L::Slot> {
        let Some(source) = self.subject.of.source else {
            return Bitboard::EMPTY;
        };
        match self.found_in(source, zone).sole() {
            Some(slot) if zone == Zone::Exile => self.s.exiled_together(slot),
            found => found.map_or(Bitboard::EMPTY, Bitboard::single),
        }
    }

    pub(crate) fn words(&self) -> Words {
        self.direct_words.unwrap_or_else(|| {
            self.s
                .words_by(self.subject.of.source.map(|source| source.slot), self.words)
        })
    }

    /// What the ability triggered on, in its owner's `zone` ([`Objects::TriggeredOnIn`]):
    /// the object itself if it is still current there, or else the new object it became by
    /// moving there as the ability triggered ([CR 400.7e]): "Abilities that trigger when an
    /// object moves from one zone to another (for example, “When this Aura is put into a
    /// graveyard from the battlefield”) can find the new object that it became in the zone
    /// it moved to when the ability triggered, if that zone is a public zone." Each move
    /// makes the slot's next incarnation, so the object the move made is the slot's
    /// incarnation after the one the trigger names, if the slot is still in `zone`. A card
    /// that has moved again since is a newer incarnation and is not found.
    ///
    /// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
    fn triggered_on_in(&self, zone: Zone) -> Bitboard<L::Slot> {
        self.subject
            .info
            .object
            .map_or(Bitboard::EMPTY, |object| self.found_in(object, zone))
    }

    /// `left` itself if it is current and in `zone`, or the new object it became by moving
    /// there, if that is a public zone and it is still there.
    fn found_in(&self, left: ObjectRef<L>, zone: Zone) -> Bitboard<L::Slot> {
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
    /// power"), or what has left the zone it was in ([`Self::departed`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn source_elsewhere(&self, objects: Objects) -> Option<ObjectRef<L>> {
        if objects == Objects::TriggeredDealer {
            return self.dealer();
        }
        if objects == Objects::Those {
            return (self.objects(objects).sorted(|card| card).first())
                .filter(|&&card| self.s.object(card).zone() == Zone::Exile)
                .map(|&card| self.s.object_ref(card));
        }
        self.departed(objects).or_else(|| {
            self.triggered_on().filter(|spell| {
                objects == Objects::TriggeredOn && self.s.object(spell.slot).zone() == Zone::Stack
            })
        })
    }

    /// The permanent `objects` named, once it has left the battlefield, as a source of damage reads
    /// it ([CR 608.2h]): "the effect uses the object's last known information." Only what the
    /// ability triggered on, what granted it and what its source was attached to are kept.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub(crate) fn departed(&self, objects: Objects) -> Option<ObjectRef<L>> {
        if objects == Objects::AttachedTo {
            return self.departed_host().map(LastKnown::object);
        }
        self.subject.info.object.filter(|&object| {
            matches!(
                objects,
                Objects::TriggeredOn
                    | Objects::TriggeringSpellTarget
                    | Objects::Granter
                    | Objects::Carried
            ) && (!self.s.is_current(object)
                || (objects == Objects::Carried && self.s.object(object.slot).is_phased_out()))
        })
    }

    /// The departed source or triggering permanent, for a condition or an instruction
    /// to explore (see CR 608.2h and see [CR 701.44c]).
    ///
    /// [CR 701.44c]: https://yawgatog.com/resources/magic-rules/#R70144c
    #[cold]
    #[inline(never)]
    pub(crate) fn departed_permanent(&self, objects: Objects) -> Option<ObjectRef<L>> {
        if objects == Objects::This {
            return (self.subject.of.source).filter(|&source| !self.s.is_current(source));
        }
        self.departed(objects)
    }

    /// What the ability's source was attached to, as it last existed, once that has left the
    /// battlefield ([`State::departed_host`]).
    fn departed_host(&self) -> Option<&LastKnown<L>> {
        self.s.departed_host(self.subject.of.source?)
    }

    /// The targets chosen for the `spec`th instance of the word "target" that were legal as
    /// the resolution began, with their places in the entry's list.
    fn targets(&self, spec: SpecIx) -> impl Iterator<Item = (TargetPlace, Target<L>)> + '_ {
        OneAtATime(placed(self.targets).filter(move |&(place, target)| {
            target.spec() == spec && self.registers.legal.contains(place)
        }))
    }

    /// The targets among [`Scene::targets`] the effect has moved, as they were last known.
    /// One an instruction set out to move and could not, as when what would have exiled it
    /// had left first (see CR 610.3b), is still what [`Scene::objects`] names, and is not here.
    pub(crate) fn moved(&self, objects: Objects) -> impl Iterator<Item = &Known<L>> + '_ {
        OneAtATime(
            (self.moved_places(objects))
                .map(|place| &self.registers.known.as_slice()[place.index()]),
        )
    }

    /// The places of [`Scene::moved`]'s targets in the entry's list.
    pub(crate) fn moved_places(&self, objects: Objects) -> impl Iterator<Item = TargetPlace> + '_ {
        let spec = if let Objects::Target(spec) = objects {
            Some(spec)
        } else {
            None
        };
        let moved = spec
            .into_iter()
            .flat_map(|spec| self.targets(spec))
            .filter(|&(place, target)| {
                self.registers.noted.contains(place)
                    && target
                        .as_object()
                        .is_some_and(|object| !self.s.is_current(object))
            })
            .map(|(place, _)| place);
        OneAtATime(moved)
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

    /// The linked cards in exile that pass `filter`.
    pub(crate) fn linked_exiles(&self, filter: Filter) -> Bitboard<L::Slot> {
        let exiled = self.objects(Objects::ExiledWithThis);
        self.passing(exiled, filter)
    }

    /// The objects `objects` names that are where they were: one that has changed zones is
    /// a new object (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)), which
    /// only [`Objects::Those`] follows.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line or few per reference.
    pub(crate) fn objects(&self, objects: Objects) -> Bitboard<L::Slot> {
        let s = self.s;
        match objects {
            Objects::This => match self.source() {
                Some(source) => Bitboard::single(source.slot),
                None => self.crafted(),
            },
            // Soulbond's "each of those creatures": the source and the creature it is paired
            // with (see CR 702.95d), or the source alone while it is unpaired.
            Objects::Pair => self.source().map_or(Bitboard::EMPTY, |source| {
                let mut pair = Bitboard::single(source.slot);
                if let Some(other) = s.paired_with(source.slot) {
                    pair.insert(other);
                }
                pair
            }),
            // The source may have left the battlefield since it chose (see CR 113.7a).
            Objects::ChosenPermanent => (self.subject.of.source)
                .map_or(Bitboard::EMPTY, |chooser| {
                    s.linked(LinkKind::ChosenAsEntered, chooser) & s.permanents().slots()
                }),
            Objects::Target(spec) => self
                .targets(spec)
                .filter_map(|(_, target)| s.current(target.as_object()?))
                .map(|object| object.reference().slot)
                .collect(),
            // See CR 303.4b: "The object or player an Aura is attached to is called enchanted."
            // Asked of the source where it is now, and of one that has left the battlefield as
            // it left.
            Objects::AttachedTo => match self.source() {
                Some(source) => s.object(source.slot).attached_to(),
                None => self.departed_attached_to(),
            }
            .map_or(Bitboard::EMPTY, Bitboard::single),
            Objects::AttachedToOf(inner) => self.hosts_of(*inner),
            Objects::Those => self.registers.outcome.objects,
            Objects::VoteLeaders => self.vote_leaders(),
            Objects::Sacrificed => self.sacrificed_objects(),
            Objects::CounteredSources => self
                .registers
                .countered_sources
                .filter(|slot| s.object(slot).zone() == Zone::Battlefield),
            Objects::SourcesToCounter => self
                .registers
                .sources_to_counter
                .filter(|slot| s.object(slot).zone() == Zone::Battlefield),
            Objects::DestroyedBySpell => self
                .registers
                .destroyed
                .filter(|slot| s.object(slot).zone() == Zone::Graveyard),
            // One that has changed zones since is a new object (see CR 400.7).
            Objects::Tapped => self.still_there(&self.registers.tapped),
            // See CR 701.17c: found in the public zone it moved to from the library.
            Objects::Milled => self
                .still_there(&self.registers.milled)
                .filter(|slot| matches!(s.object(slot).zone(), Zone::Graveyard | Zone::Exile)),
            Objects::Discarded => self.discarded(),
            Objects::DiscardedBy(players) => self.discarded_by(self.players(*players)),
            Objects::ExiledThisWay => self
                .still_there(&self.registers.exiled)
                .filter(|slot| s.object(slot).zone() == Zone::Exile),
            Objects::PutIntoGraveyardThisWay => self
                .still_there(&self.registers.put_into_graveyard)
                .filter(|slot| s.object(slot).zone() == Zone::Graveyard),
            Objects::Each => self
                .registers
                .each
                .map_or(Bitboard::EMPTY, Bitboard::single),
            Objects::LastOfThose => self.registers.outcome.last.into_iter().collect(),
            // See CR 701.20d: "If cards in a player's library are shuffled or otherwise
            // reordered, any revealed cards that are reordered stop being revealed and
            // become new objects." Read only the objects still in a library.
            Objects::LookedAt => {
                self.still_there(&self.registers.looked) & self.s.in_zone(Zone::Library)
            }
            Objects::ExceptThose(objects) => {
                self.objects(*objects) & !self.registers.outcome.objects
            }
            Objects::ExceptThoseOf(objects, players) => {
                self.objects(*objects) & !self.those_controlled_by(*players)
            }
            Objects::LibraryTop { players, count } => self.library_top(*players, *count),
            Objects::LibraryBottom { players, count } => self.library_bottom(*players, *count),
            Objects::AllButLibraryBottom { players, count } => {
                self.all_but_library_bottom(*players, count)
            }
            // "A creature card from among them": the members of the set, as the set says them,
            // that pass the filter.
            Objects::Matching(objects, filter) => self.passing(self.objects(*objects), filter),
            // Both cards of a manifest dread that could manifest neither: the trigger records
            // one, and the other is linked to it, wherever the first now is.
            // The cards of a "one or more" trigger that names them are a carried group.
            Objects::TriggeredOn
                if self.subject.info.carries_group()
                    && crate::stack::trigger::zone_batch::names_the_batch(
                        crate::stack::trigger::ability(self.t, &self.subject.of),
                    ) =>
            {
                s.carried_group(self.subject.info)
            }
            Objects::TriggeredOn => {
                let buried = (self.subject.info.object)
                    .map_or(Bitboard::EMPTY, |object| s.linked(LinkKind::Buried, object));
                self.triggered_on().map_or_else(
                    || buried | self.died_watched(),
                    |object| buried | Bitboard::single(object.slot),
                )
            }
            Objects::Carried | Objects::CarriedYouControl => {
                self.carried_objects(objects == Objects::CarriedYouControl)
            }
            Objects::CarriedPart(part) => self.carried_part(part),
            Objects::TriggeredOnIn(zone) => self.triggered_on_in(zone),
            Objects::TriggeredDealer => (self.dealer())
                .filter(|&dealer| s.is_current(dealer))
                .map_or(Bitboard::EMPTY, |dealer| Bitboard::single(dealer.slot)),
            Objects::TriggeringSpellTarget => (self.triggered_on())
                .map_or(Bitboard::EMPTY, |object| Bitboard::single(object.slot)),
            Objects::ThisIn(zone) => self.this_in(zone),
            // See CR 607.2a: cards exiled with or put onto the battlefield with this object,
            // whether or not this object is still current (see CR 400.7).
            Objects::ExiledWithThis => {
                let of = &self.subject.of;
                (of.source).map_or(Bitboard::EMPTY, |s0| {
                    s.exiled_with_read_by(self.t, of.card, s0)
                })
            }
            Objects::LastExiledCreatureWithThis => (self.subject.of.source)
                .and_then(|source| s.last_exiled_creature(self.t, source))
                .map_or(Bitboard::EMPTY, Bitboard::single),
            Objects::PutOntoBattlefieldWithThis => (self.subject.of.source)
                .map_or(Bitboard::EMPTY, |s0| {
                    s.linked(LinkKind::PutOntoBattlefieldWith, s0)
                }),
            // See CR 701.72c. A phased-out one is treated as though it doesn't exist (see
            // CR 702.26b).
            Objects::AssimilatedWithThis => (self.subject.of.source)
                .map_or(Bitboard::EMPTY, |s0| {
                    s.linked(LinkKind::AssimilatedWith, s0) & s.permanents().slots()
                }),
            Objects::Convoked => (self.subject.of.source).map_or(Bitboard::EMPTY, |s0| {
                linked::convoked(s, self.t, s0, self.you())
            }),
            Objects::BlockedEarlierBy(&blockers) => {
                self.met_in_blocks(blockers, &|blocker| s.blocked_earlier_by(blocker))
            }
            Objects::BlockedOrWasBlockedByThisTurn(&named) => {
                self.met_in_blocks(named, &|creature| s.in_block_this_turn_with(creature))
            }
            Objects::WasAttachedToThis(&filter) => {
                let named = (self.subject.of.source)
                    .map_or(Bitboard::EMPTY, |s0| s.linked(LinkKind::WasAttachedTo, s0));
                self.passing(named & s.permanents().slots(), filter)
            }
            Objects::WasAttachedToTarget(spec, &filter) => {
                self.passing(self.attached_to_target(spec), filter)
            }
            Objects::HostOfTarget(spec) => self.host_of_target(spec),
            Objects::OtherExiledWithThis => self.other_exiled_with_this(),
            // See CR 121.1: "A player draws a card by putting the top card of their library
            // into their hand." Each such card remembers it until it leaves the hand or the
            // turn ends.
            Objects::DrawnThisTurn(players) => {
                let mut drawn = Bitboard::EMPTY;
                for player in self.players(*players).in_seat_order() {
                    drawn |= s.drawn_this_turn(player);
                }
                drawn
            }
            // See CR 701.20a and see CR 400.7: the cards these players showed that are still the
            // same objects ("An object that moves from one zone to another becomes a new object").
            Objects::RevealedBy(players) => {
                let mut revealed = Bitboard::EMPTY;
                let who = self.players(*players);
                for &(player, object) in &self.registers.revealed {
                    if who.contains(player) && s.current(object).is_some() {
                        revealed.insert(object.slot);
                    }
                }
                revealed
            }
            Objects::RevealedAsNamed => self.revealed_as_named(),
            // See CR 608.2k: what the cost took, while it is the object it was (see CR 400.7).
            // One that has left is read from its last-known row ([`Scene::departed_paid`]).
            // What granted the ability is kept in the same place (see CR 201.5a).
            Objects::Paid(_) if self.subject.info.carries_group() => self.paid_group_slots(),
            Objects::ExiledForThisCost => self.exiled_for_this_cost(),
            Objects::Paid(_) | Objects::Granter => self
                .paid_object()
                .and_then(|paid| s.current(paid))
                .map_or(Bitboard::EMPTY, |paid| {
                    Bitboard::single(paid.reference().slot)
                }),
            // Of a token, what created it, while that is on the battlefield (see CR 201.5a).
            Objects::Creator => (self.source().and_then(|token| s.created_by(token.slot)))
                .map_or(Bitboard::EMPTY, Bitboard::single),
            // "The cards in your library": a zone each player has one of holds its owner's
            // cards, which is the whole of what the filter asks.
            Objects::All {
                zone: zone @ (Zone::Library | Zone::Hand | Zone::Graveyard),
                filter: Filter::Whose(&Players::You),
            } => s.only_cards(s.zone(ZoneKey::Of(self.you(), zone))),
            // See CR 400.1: "Each player has their own library, hand, and graveyard."
            Objects::InZoneOf {
                zone,
                players,
                filter,
            } => {
                let within = self.zone_of(*players, zone);
                self.passing(within, filter)
            }
            // See CR 400.1: "Each player has their own library, hand, and graveyard."
            Objects::CardsIn { players, zones } => {
                let mut cards = Bitboard::EMPTY;
                for player in self.players(*players).in_seat_order() {
                    for &zone in zones {
                        cards |= s.zone(ZoneKey::Of(player, zone));
                    }
                }
                s.only_cards(cards)
            }
            Objects::All { zone, filter } => {
                let within = match zone {
                    Zone::Battlefield => s.battlefield().iter().copied().collect(),
                    Zone::Stack => casting::spells(s),
                    Zone::Library | Zone::Hand | Zone::Graveyard | Zone::Exile => {
                        s.only_cards(s.in_zone(zone))
                    }
                    Zone::Nowhere | Zone::Merged | Zone::Outside | Zone::Ante | Zone::Command => {
                        s.in_zone(zone)
                    }
                };
                self.passing(within, filter)
            }
            // See CR 611.3b: the cards in every zone, the spells and the permanents.
            Objects::Everywhere(filter) => {
                let mut within: Bitboard<L::Slot> = s.battlefield().iter().copied().collect();
                within |= casting::spells(s);
                for zone in [Zone::Library, Zone::Hand, Zone::Graveyard, Zone::Exile] {
                    within |= s.in_zone(zone);
                }
                self.passing(within, filter)
            }
            // "This card and target land card": both sets.
            Objects::And(one, other) => self.objects(*one) | self.objects(*other),
            // "Each other creature": the set without the ability's source. A source that has
            // changed zones since is a new object (see CR 400.7), which is "other".
            Objects::Other(objects) => {
                let mut others = self.objects(*objects);
                if let Some(source) = self.source() {
                    others.remove(source.slot);
                }
                others
            }
        }
    }

    /// The controller of one of [`Objects::Those`]: of a permanent or a spell, its controller
    /// (see [CR 108.4](https://yawgatog.com/resources/magic-rules/#R1084)): "A card doesn't have
    /// a controller unless that card represents a permanent or spell". Of a card anywhere
    /// else that the last instruction to move any set out to move, the player who controlled
    /// it as that instruction did ([`Registers::controlled`], CR 608.2h), and of any other
    /// its owner (see CR 108.4a).
    fn controller(&self, slot: L::Slot, moved: bool) -> Seat {
        let now = self.controller_now(slot);
        if !moved || matches!(self.s.object(slot).zone(), Zone::Battlefield | Zone::Stack) {
            return now;
        }
        self.s
            .players()
            .in_seat_order()
            .find(|player| self.registers.controlled[player.index()].contains(slot))
            .unwrap_or(now)
    }

    /// The object in `slot`, one [`Objects::Each`] names, as it last was on the battlefield or
    /// the stack, if it was a target that an instruction moved (see CR 608.2h).
    #[cold]
    #[inline(never)]
    pub(crate) fn target_moved(&self, slot: L::Slot) -> Option<&Known<L>> {
        if matches!(self.s.object(slot).zone(), Zone::Battlefield | Zone::Stack) {
            return None;
        }
        placed(self.targets)
            .find(|&(place, target)| {
                self.registers.noted.contains(place)
                    && (target.as_object())
                        .is_some_and(|object| object.slot == slot && !self.s.is_current(object))
            })
            .map(|(place, _)| &self.registers.known.as_slice()[place.index()])
    }

    /// Who controls the object in `slot`, one [`Objects::Each`] names, or who controlled it as
    /// an instruction moved it, if it was a target ([`Scene::target_moved`]).
    pub(crate) fn last_controller(&self, slot: L::Slot) -> Seat {
        self.target_moved(slot)
            .map_or_else(|| self.controller_now(slot), |known| known.controller)
    }

    /// What is known of the object in `slot` as it is now, for an effect about to move it.
    pub(crate) fn known(&self, slot: L::Slot) -> Known<L> {
        Known {
            damaged: self.t.can(crate::table::Capability::PermanentDamaged)
                && self.s.was_damaged(slot),
            attacking: self.s.object(slot).is_attacking(),
            controller: self.controller_now(slot),
            owner: self.s.object(slot).owner(),
            copiable: Some(self.s.copiable(slot)),
            name_set: self.s.name_set(self.t, slot),
            power: self.s.power(self.t, slot),
            toughness: self.s.toughness(self.t, slot),
            colors: self.s.colors(self.t, slot),
            types: self.s.types(self.t, slot),
            mana_value: u32::try_from(self.s.mana_value(self.t, slot)).unwrap_or(u32::MAX),
            mana_spent: self.kept_mana_spent(slot),
            counters: self.s.counters(slot).held(),
            host: (self.s.object(slot).attached_to()).map(|host| self.s.object_ref(host)),
            inherited: self.s.inherited(slot),
        }
    }

    /// Whether `names` names some permanent and none of those it names has `mark`.
    fn none_marked(&self, names: Objects, mark: ObjectMarks) -> bool {
        let objects = self.objects(names);
        !objects.is_empty() && !objects.any(|slot| self.s.marks(slot).contains(mark))
    }

    pub(crate) fn passing(&self, objects: Bitboard<L::Slot>, filter: Filter) -> Bitboard<L::Slot> {
        // Filters needing resolution state (`SameName`: names, defending/target player).
        if self.t.can(crate::table::Capability::SameName)
            && (filter.compares_names()
                || self.t.can(crate::table::Capability::ReadsDefendingPlayer)
                    && filter.reads_defending_player()
                || filter.reads_target_player()
                || self.t.can(crate::table::Capability::CountsAsNamed)
                    && super::named::looks_for_a_name(&filter))
        {
            return self.passing_by_name(objects, filter);
        }
        if self.t.can(crate::table::Capability::ManaValueAmount) && filter.reads_amount().is_some()
        {
            return self.passing_by_name(objects, filter);
        }
        // A chosen value is the resolution's, or its source's memo.
        if self.t.can(crate::table::Capability::ReadsChosen) && filter.reads_chosen() {
            return self.passing_by_name(objects, filter);
        }
        // "That saddled it this turn" reads the resolution's source.
        if self.t.can(crate::table::Capability::ReadsMountedBy) && filter.reads_mounted_by() {
            return self.passing_by_name(objects, filter);
        }
        // The players the ability's source damaged are read from it, or as it last existed.
        if self.t.can(crate::table::Capability::ReadsDamagedPlayers)
            && filter.reads_damaged_players()
        {
            return self.passing_by_name(objects, filter);
        }
        filter.select_x(
            self.s,
            self.t,
            objects,
            self.you(),
            &self.words(),
            vellum_kernel::UnsignedNumber::to_u32_saturating(self.x_value()),
        )
    }

    /// The number of times this ability's source was kicked: `repeated`, its multikicker or
    /// squad payments, and otherwise one for each of its one or two kickers it paid (see
    /// CR 702.33b). Those are not counted as they are paid, so each is read as
    /// [`Scene::paid`] reads it.
    fn kicks(&self, repeated: L::Count) -> i64 {
        match repeated.to_i64() {
            0 => {
                i64::from(self.paid(CastingKind::Kicker))
                    + i64::from(self.paid(CastingKind::SecondKicker))
            }
            repeated => repeated,
        }
    }

    /// The number of times this ability's source, which has left, was kicked. See [CR 608.2h]:
    /// "the effect uses the object's last known information." An enters ability that reads the
    /// number kept it as it triggered (`trigger::entered`), in a game with a cost paid any number
    /// of times. Any other ability reads 0.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn departed_kicks(&self) -> i64 {
        if !crate::stack::trigger::ability(self.t, &self.subject.of).counts_kicks_as_it_enters() {
            return 0;
        }
        self.kicks(if self.t.can(crate::table::Capability::Replicate) {
            self.subject.info.amount
        } else {
            L::Count::ZERO
        })
    }
}
