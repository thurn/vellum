//! Prevention shields in the Effects store (see [CR 615.1]): "Such effects watch for a damage event
//! that would happen and completely or partially prevent the damage that would be dealt. They
//! act like “shields” around whatever they're affecting."
//!
//! Each shield is one entry on a player or permanent, with the payload [`Payload::Prevent`],
//! lasting until end of turn. Its scope says which damage it matches, and its limit says
//! how much it prevents. A shield that can be used up ends once it reaches its limit
//! ([`State::prevent_with`]).
//!
//! [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
//!
//! Implements: CR 400.7c, CR 615.7, CR 615.8

use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue, Small, UnsignedNumber as _};
use crate::object::ObjectRef;
use crate::reference::Permanent;
use crate::relayout::{number, slot};
use crate::state::{DelayedTrigger, StackEntry, State};
use vellum_card::{AbilityIx, Colors, CombatSide, CounterKind, FaceAbility, FaceIx};

use super::{Affects, ContinuousEffect, Kinds, Payload, Subject};

mod payload;
mod scope;
mod source_rider;

pub use scope::ShieldScope;
pub use source_rider::{
    LinkedRider, PlayerRider, ReflectRider, ReturnRider, SourcePlayerRider, SourceRider,
};

/// A prevention shield ([`Payload::Prevent`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shield<L: Layout = Small> {
    pub limit: ShieldLimit<L>,
    pub scope: ShieldScope,
    pub filter: ShieldFilter<L>,
}

/// What a prevention shield is limited to besides the side of the damage it is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShieldFilter<L: Layout = Small> {
    /// Nothing: it is about the player or permanent it is on, and damage from any source.
    Any,
    /// As [`ShieldFilter::Any`], keeping the permanent that created a combat shield for
    /// display. The shield still applies if that permanent leaves (see CR 611.2a).
    CreatedBy(ObjectRef<L>),
    /// Damage from the source a player chose for it.
    Source(ChosenSource<L>),
    /// Damage from the source a player chose for it "that shares a color with" other objects:
    /// the chosen object and those objects' colors as the shield began. The source must still
    /// have one of them as it would deal damage (see CR 615.9).
    SourceOfColors(ObjectRef<L>, Colors),
    /// Damage from this specific object to the shielded permanent: both identities were captured
    /// when the shield was created (see [CR 615.1a]). No filter is rechecked (see CR 615.9, which
    /// applies only to chosen sources with a property filter).
    ///
    /// [CR 615.1a]: https://yawgatog.com/resources/magic-rules/#R6151a
    FromObject(ObjectRef<L>),
    /// Damage to the permanent it is on that a resolving spell or ability which targets that
    /// permanent would cause ([`vellum_card::Prevention::CausedByTargeting`]). `resolving` says that
    /// what resolves now targets it ([`State::wake_targeting_shields`]).
    Targeting { resolving: bool },
    /// Damage to the permanents a filter accepts as the damage would be dealt, and not the
    /// player the shield is on, whom the filter reads as "you": "Prevent all damage that would
    /// be dealt to creatures you control this turn." The effect changes no characteristics, so
    /// it covers a creature that arrives later (see [CR 611.2c]): "A continuous effect generated
    /// by the resolution of a spell or ability that doesn't modify the characteristics or change
    /// the controller of any objects modifies the rules of the game, so it can affect objects
    /// that weren't affected when that continuous effect began."
    ///
    /// For "creatures target opponent controls" ([`vellum_card::Objects::InZoneOf`]) the shield is
    /// on that player instead, and covers only what that player controls as damage would be dealt.
    ///
    /// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
    Permanents(FilterAt),
    /// [`ShieldFilter::Permanents`], but for one object: "Prevent all combat damage that other
    /// creatures would deal this turn." The object is the source of the ability that made the
    /// shield, as it was then. If it leaves and comes back, it is a new object (see CR 400.7), and
    /// one of the others. Haze Frog.
    OtherPermanents(ChosenSource<L>),
    /// Damage to the player it is on from the sources a filter accepts as each would deal its
    /// damage, with no source chosen ([`vellum_card::Prevention::AllFromSources`],
    /// [`vellum_card::Prevention::AllFromAnySource`]): "Prevent all
    /// damage that would be dealt to you [...] this turn by creatures."
    Sources(FilterAt),
    /// Damage to the player or permanent it is on from every source that is this color as it would
    /// deal its damage. A player chose the color as the shield began (see CR 608.2d), and no later
    /// choice changes it: "Prevent all damage that would be dealt to another target creature this
    /// turn by sources of the color of your choice."
    OfColor(Colors),
    /// Damage to the player it is on from every creature on the battlefield that has this creature
    /// type as it would deal its damage. The source of the ability had chosen the type as the shield
    /// began ([`crate::chosen::ChosenValue::CreatureType`]), and may have left since: "a creature of
    /// the chosen type would deal damage to you".
    OfCreatureType(Option<u8>),
    /// Damage from any source, as [`ShieldFilter::Any`], and what the shield does right after it
    /// prevents some: "If damage is prevented this way, [effect]" (see CR 615.5).
    Then(ShieldRider<L>),
    /// One shield on its controller for damage to that player and their permanents.
    /// The shield's timestamp identifies the rider even when two spells name one target.
    Linked(LinkedRider<L>),
    /// Damage from any source, as [`ShieldFilter::Any`], and the spell that made the shield deals
    /// as much to its second target right after the shield prevents some: "If damage is prevented
    /// this way, [this] deals that much damage to any target" (see CR 615.5). Acolyte's Reward.
    DealsTo(LinkedRider<L>),
    /// [`ShieldFilter::DealsTo`] of a spell whose second target is a player.
    DealsToPlayer(PlayerRider<L>),
    /// Damage from the source a player chose, and the spell that made the shield deals as much to
    /// that source's controller right after the shield prevents some: "If damage is prevented this
    /// way, [this] deals that much damage to that source's controller" (see CR 615.5). The source was
    /// chosen among all of them, so there is no filter for it to pass again before its damage is
    /// prevented. The spell may deal damage back for some sources alone ([`ReturnRider::at`]).
    DealsBack(ReturnRider<L>),
    /// Damage from the source a player chose, and the spell that made the shield deals as much to
    /// its target right after the shield prevents some: "Prevent the next 3 damage that a source of
    /// your choice would deal to you and/or permanents you control this turn. If damage is prevented
    /// this way, [this] deals that much damage to any target" (see CR 615.5). The source was chosen
    /// among all of them, so there is no filter for it to pass again (see CR 615.9), and the ability
    /// that deals the damage is the only such one of the spell's card
    /// ([`vellum_card::CardDef::deals_prevented`]).
    SourceDealsTo(SourceRider<L>),
    /// [`ShieldFilter::SourceDealsTo`] of a spell whose target is a player.
    SourceDealsToPlayer(SourcePlayerRider<L>),
    /// Damage dealt by one object, the rider's target, and what the shield does right after it
    /// prevents some: "Prevent all damage target spell would deal this turn. You gain life equal to
    /// the damage prevented this way" (see CR 615.5). The shield is kept for the player who made it
    /// and not on the object, since an effect on an object ends as the object changes zones: a
    /// permanent spell becomes a permanent (see CR 400.7c), and a creature may be sacrificed to deal
    /// its damage.
    ByObject(LinkedRider<L>),
    /// Damage dealt by the creatures that are on this side of a block with one object as each
    /// would deal it, whatever it is dealt to: "Prevent all combat damage that would be dealt
    /// this turn by [...] each creature blocking it." The object is the target as the shield
    /// began, and the shield covers none once it has left the battlefield. The blocks are read
    /// anew for each damage event, so a creature that blocks later is covered (see CR 611.2c).
    /// The shield is kept for the player who made it.
    InCombatWith(CombatSide, ObjectRef<L>),
    /// Damage to the player it is on and to the permanents that a filter accepts, from the sources
    /// that another accepts, each read as the damage would be dealt. The spell that made the shield
    /// deals as much to each source that is a creature, or to the controller of each that is not,
    /// right after the shield prevents some ([`vellum_card::KeywordEffect::ReflectPrevented`]).
    Reflects(ReflectRider<L>),
    /// What the shield does for each 1 damage "prevented this way", and which damage it is about
    /// ([`vellum_card::Prevention::AllThen`]).
    Follows(ShieldFollow),
}

/// What a shield that is not used up does right after it prevents damage (see CR 615.5).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShieldFollow {
    /// Damage from any source to the permanent it is on, as [`ShieldFilter::Any`]: the player `by`,
    /// whose spell made the shield, puts as many of these counters on that permanent.
    Counters { kind: CounterKind, by: Seat },
    /// Damage from any source to the permanent it is on, as [`ShieldFilter::Any`]: the player `by`,
    /// whose ability made the shield, puts as many of these counters on that permanent, even if the
    /// damage can't be prevented (see CR 615.12). Gatta and Luzzu.
    CountersOfDamage { kind: CounterKind, by: Seat },
    /// Damage by the permanents a filter accepts, as [`ShieldFilter::Permanents`]: the player it is
    /// on, who made it, gains as much life.
    GainLife(FilterAt),
    /// Damage from any source to what it is on, as [`ShieldFilter::Any`]: the player, whose spell
    /// made the shield, gains as much life.
    GainLifeBy(Seat),
}

impl<L: Layout> ShieldFilter<L> {
    /// Whether it is about damage to or by the permanents a filter accepts, or damage by one object,
    /// and not damage to the player it is kept for. It lasts as long as it says though that player leaves the game, since
    /// only effects that give a player control end then (see CR 800.4a).
    pub fn is_of_a_group(self) -> bool {
        matches!(
            self,
            Self::Permanents(_)
                | Self::OtherPermanents(_)
                | Self::Follows(ShieldFollow::GainLife(_))
                | Self::ByObject(_)
                | Self::InCombatWith(..)
        )
    }

    /// The spell that will deal damage because of what the shield prevents, and the permanent it
    /// is dealt to, if it is one.
    pub fn dealing(self) -> Option<(ObjectRef<L>, Option<ObjectRef<L>>)> {
        match self {
            Self::Linked(link) | Self::DealsTo(link) => Some((link.spell(), Some(link.target()))),
            Self::DealsToPlayer(rider) => Some((rider.spell, None)),
            Self::DealsBack(rider) => Some((rider.spell(), None)),
            Self::Reflects(rider) => Some((rider.spell, None)),
            Self::SourceDealsTo(rider) => Some((rider.spell(), Some(rider.target()))),
            Self::SourceDealsToPlayer(rider) => Some((rider.spell(), None)),
            Self::Any
            | Self::CreatedBy(_)
            | Self::Targeting { .. }
            | Self::Source(_)
            | Self::SourceOfColors(..)
            | Self::FromObject(_)
            | Self::Permanents(_)
            | Self::OtherPermanents(_)
            | Self::Sources(_)
            | Self::OfColor(_)
            | Self::Follows(_)
            | Self::OfCreatureType(_)
            | Self::ByObject(_)
            | Self::InCombatWith(..)
            | Self::Then(_) => None,
        }
    }

    fn relayout<M: Layout>(self) -> ShieldFilter<M> {
        match self {
            ShieldFilter::Any => ShieldFilter::Any,
            ShieldFilter::CreatedBy(o) => ShieldFilter::CreatedBy(ObjectRef {
                slot: slot(o.slot),
                incarnation: o.incarnation,
            }),
            ShieldFilter::Source(source) => ShieldFilter::Source(source.relayout()),
            ShieldFilter::OtherPermanents(but) => ShieldFilter::OtherPermanents(but.relayout()),
            ShieldFilter::FromObject(o) => ShieldFilter::FromObject(ObjectRef {
                slot: slot(o.slot),
                incarnation: o.incarnation,
            }),
            ShieldFilter::Targeting { resolving } => ShieldFilter::Targeting { resolving },
            ShieldFilter::Permanents(at) => ShieldFilter::Permanents(at),
            ShieldFilter::Sources(at) => ShieldFilter::Sources(at),
            ShieldFilter::OfColor(color) => ShieldFilter::OfColor(color),
            ShieldFilter::SourceOfColors(o, colors) => ShieldFilter::SourceOfColors(
                ObjectRef {
                    slot: slot(o.slot),
                    incarnation: o.incarnation,
                },
                colors,
            ),
            ShieldFilter::Follows(follow) => ShieldFilter::Follows(follow),
            ShieldFilter::OfCreatureType(kind) => ShieldFilter::OfCreatureType(kind),
            ShieldFilter::Linked(link) => ShieldFilter::Linked(link.relayout()),
            ShieldFilter::Reflects(rider) => ShieldFilter::Reflects(rider.relayout()),
            ShieldFilter::ByObject(rider) => ShieldFilter::ByObject(rider.relayout()),
            ShieldFilter::InCombatWith(side, o) => ShieldFilter::InCombatWith(
                side,
                ObjectRef {
                    slot: slot(o.slot),
                    incarnation: o.incarnation,
                },
            ),
            ShieldFilter::DealsTo(link) => ShieldFilter::DealsTo(link.relayout()),
            ShieldFilter::DealsToPlayer(rider) => ShieldFilter::DealsToPlayer(PlayerRider {
                spell: ObjectRef {
                    slot: slot(rider.spell.slot),
                    incarnation: rider.spell.incarnation,
                },
                player: rider.player,
                face: rider.face,
                ability: rider.ability,
            }),
            ShieldFilter::DealsBack(rider) => ShieldFilter::DealsBack(rider.relayout()),
            ShieldFilter::SourceDealsTo(rider) => ShieldFilter::SourceDealsTo(rider.relayout()),
            ShieldFilter::SourceDealsToPlayer(rider) => {
                ShieldFilter::SourceDealsToPlayer(rider.relayout())
            }
            ShieldFilter::Then(rider) => ShieldFilter::Then(ShieldRider {
                by: rider.by.map(|by| ObjectRef {
                    slot: slot(by.slot),
                    incarnation: by.incarnation,
                }),
                face: rider.face,
                ability: rider.ability,
                you: rider.you,
            }),
        }
    }
}

/// The additional effect of a prevention shield, which is carried out right after the damage
/// would have been dealt ([`vellum_card::Replacement::IF_PREVENTED`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ShieldRider<L: Layout = Small> {
    /// The permanent whose ability made the shield, as it was then. It may have left since.
    pub by: Option<ObjectRef<L>>,
    /// The face of the shield's card with the effect, and the place of the ability that holds it.
    pub face: FaceIx,
    pub ability: AbilityIx,
    /// The player whose ability made the shield: "you" to the effect.
    pub you: Seat,
}

/// Where the filter of a shield is written, and the words it is read through.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FilterAt {
    /// The face of the shield's card, and its ability (none for the face's spell), that made
    /// the shield.
    pub face: FaceIx,
    pub ability: Option<FaceAbility>,
    /// The words of the text the filter is read through, by their index among the state's captured
    /// ones ([`State::words_by`]): those of the ability's source as the ability went on the stack,
    /// which the shield keeps once that object has changed or gone ([`vellum_card::Words`]).
    pub words: u8,
    /// Which prevention instruction of that ability made the shield, counted from 0 in the order the
    /// ability is written. The branches of an "if", or two instructions of one text, may each prevent
    /// the damage of different permanents.
    pub instruction: u8,
}

/// When a prevention shield is used up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShieldLimit<L: Layout = Small> {
    /// Prevents all matching damage until its duration expires (see [CR 615.3]).
    ///
    /// [CR 615.3]: https://yawgatog.com/resources/magic-rules/#R6153
    All,
    /// Prevents the next instance of damage ([CR 615.8]), "regardless of how much damage that
    /// is."
    ///
    /// [CR 615.8]: https://yawgatog.com/resources/magic-rules/#R6158
    NextTime,
    /// Prevents the next instance of damage but for this much of it, and is then used up.
    NextTimeAllBut(L::Count),
    /// Prevents half of the next instance of damage, rounded down, and is then used up.
    NextTimeHalf,
    /// Prevents up to this much of the next instance of damage, and is then used up.
    NextTimeUpTo(L::Count),
    /// The remaining amount ([CR 615.7]): "Preventing 1 damage reduces the remaining shield
    /// by 1."
    ///
    /// [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157
    Next(L::Count),
}

impl<L: Layout> ShieldLimit<L> {
    fn relayout<M: Layout>(self) -> ShieldLimit<M> {
        match self {
            Self::All => ShieldLimit::All,
            Self::NextTime => ShieldLimit::NextTime,
            Self::NextTimeHalf => ShieldLimit::NextTimeHalf,
            Self::Next(left) => ShieldLimit::Next(number(left)),
            Self::NextTimeAllBut(dealt) => ShieldLimit::NextTimeAllBut(number(dealt)),
            Self::NextTimeUpTo(most) => ShieldLimit::NextTimeUpTo(number(most)),
        }
    }
}

const _: () = assert!(size_of::<Shield<Small>>() <= 14);

/// An object that a shield is about, and where the filter beside it is written: the one object that
/// [`ShieldFilter::OtherPermanents`] leaves out, or the source of damage a player chose for a shield
/// (see [CR 609.7a]): "If an effect requires a player to choose a source of damage, they may choose a
/// permanent; a spell on the stack (including a permanent spell); any object referred to by an object
/// on the stack". Its fields are laid out singly, which leaves no padding, so that a Small effect
/// stays at 24 bytes.
///
/// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChosenSource<L: Layout = Small> {
    slot: L::Slot,
    face: FaceIx,
    incarnation: u16,
    ability: Option<FaceAbility>,
    words: u8,
    instruction: u8,
}

impl<L: Layout> ChosenSource<L> {
    pub fn new(object: ObjectRef<L>, filter: FilterAt) -> Self {
        Self {
            slot: object.slot,
            face: filter.face,
            incarnation: object.incarnation,
            ability: filter.ability,
            words: filter.words,
            instruction: filter.instruction,
        }
    }

    /// The object as the shield began. A chosen source is the permanent it became if it was chosen
    /// as a permanent spell ([`State::carry_spell_shields`]).
    pub fn object(self) -> ObjectRef<L> {
        ObjectRef {
            slot: self.slot,
            incarnation: self.incarnation,
        }
    }

    /// The filter a source was chosen by, which it must still pass as it would deal damage (see
    /// [CR 615.9]): "When the source would deal damage, the shield rechecks the source's properties.
    /// If the properties no longer match, the damage isn't prevented or replaced and the shield isn't
    /// used up." For [`ShieldFilter::OtherPermanents`], the filter of the permanents it is about.
    ///
    /// [CR 615.9]: https://yawgatog.com/resources/magic-rules/#R6159
    pub fn filter(self) -> FilterAt {
        FilterAt {
            face: self.face,
            ability: self.ability,
            words: self.words,
            instruction: self.instruction,
        }
    }

    fn relayout<M: Layout>(self) -> ChosenSource<M> {
        ChosenSource {
            slot: slot(self.slot),
            face: self.face,
            incarnation: self.incarnation,
            ability: self.ability,
            words: self.words,
            instruction: self.instruction,
        }
    }
}

impl<L: Layout> std::hash::Hash for ChosenSource<L> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        // ObjectRef hashes each incarnation relative to the current object for repetition.
        (self.object(), self.filter()).hash(state);
    }
}

/// A shield on a player or a permanent as the rules read it: where it is in the store, the
/// card whose spell or ability made it, and the shield.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShieldAt<L: Layout = Small> {
    /// Its place among the store's entries, which [`State::prevent_with`] takes back.
    pub at: usize,
    pub source: L::Card,
    /// When it began: what tells it from another shield as entries before it end.
    pub timestamp: u16,
    /// The player it is on, if it is on one: "you" to a [`ShieldFilter::Permanents`] and a
    /// [`ShieldFilter::Sources`].
    pub player: Option<Seat>,
    pub shield: Shield<L>,
}

impl<L: Layout> State<L> {
    /// A shield can still name its chosen source after it has left, as can a linked
    /// shield that makes the resolving spell deal damage (see CR 609.7a).
    pub(crate) fn shield_names_source(&self, object: ObjectRef<L>) -> bool {
        let watching = Kinds::PREVENTION | Kinds::DAMAGE;
        self.effects.of(watching).iter().any(|entry| {
            entry.objects_of_shield().contains(&Some(object))
                || matches!(entry.payload,
                    Payload::Prevent(Shield { filter, .. })
                        if filter.dealing().is_some_and(|(spell, _)| spell == object))
        })
    }

    /// The objects named by waiting replacement and prevention effects, among them the spell that will
    /// deal damage because of what its shield prevents.
    pub fn replacement_references(&self) -> impl Iterator<Item = ObjectRef<L>> + '_ {
        self.effects
            .of(Kinds::MOVE | Kinds::PREVENTION | Kinds::DAMAGE)
            .iter()
            .flat_map(|effect| {
                if let Payload::Move(_) = effect.payload {
                    [effect.affected.as_object(), None, None]
                } else if let Payload::Prevent(shield) = effect.payload {
                    let spell = shield.filter.dealing().map(|(spell, _)| spell);
                    let [one, other] = effect.objects_of_shield();
                    [one, other, spell]
                } else if let Payload::Damage(damage) = effect.payload {
                    [
                        damage.from(),
                        effect.affected.as_object(),
                        damage.protected(),
                    ]
                } else {
                    [None, None, None]
                }
            })
            .flatten()
    }

    /// Objects named by the stack and waiting effects (see [CR 609.7a]), including the entry
    /// taken off the stack to resolve. The picker can name current objects by slot. Keep each
    /// departed object once, in reference order, so the view can identify it even after its
    /// slot has been reused. A numbered choice counts from one in this list before filtering.
    ///
    /// [CR 609.7a]: https://yawgatog.com/resources/magic-rules/#R6097a
    pub fn damage_source_references(
        &self,
        resolving: Option<&StackEntry<L>>,
    ) -> (Bitboard<L::Slot>, Vec<ObjectRef<L>>) {
        let mut current = Bitboard::EMPTY;
        let mut departed = Vec::new();
        let referenced = self
            .stack()
            .iter()
            .chain(resolving)
            .flat_map(StackEntry::object_references)
            .chain(
                self.delayed()
                    .iter()
                    .flat_map(DelayedTrigger::object_references),
            )
            .chain(self.replacement_references());
        for object in referenced {
            if self.is_current(object) {
                current.insert(object.slot);
            } else if !departed.contains(&object) {
                departed.push(object);
            }
        }
        (current, departed)
    }

    /// Changes the source of each shield that named `spell` to `permanent`, if `permanent`
    /// is what the spell became as it resolved, its slot's next object ([CR 400.7c]):
    /// "Prevention effects that apply to damage from a permanent spell on the stack continue
    /// to apply to damage from the permanent that spell becomes." The same is done for a
    /// redirection of the damage of a chosen source ([`super::DamageEffect::from`]).
    ///
    /// [CR 400.7c]: https://yawgatog.com/resources/magic-rules/#R4007c
    #[cold]
    #[inline(never)]
    pub fn carry_spell_shields(&mut self, spell: ObjectRef<L>, permanent: Permanent<L>) {
        let permanent = ObjectRef::from(permanent);
        if permanent.slot != spell.slot
            || spell.incarnation.checked_add(1) != Some(permanent.incarnation)
        {
            return;
        }
        for effect in self.effects.entries.as_mut_slice() {
            if let Payload::Damage(damage) = &mut effect.payload
                && damage.from() == Some(spell)
            {
                *damage = damage.with_from(Some(permanent));
            }
            let Payload::Prevent(shield) = &mut effect.payload else {
                continue;
            };
            let source = match &mut shield.filter {
                ShieldFilter::Source(chosen) => {
                    if chosen.object() == spell {
                        *chosen = ChosenSource::new(permanent, chosen.filter());
                    }
                    continue;
                }
                ShieldFilter::SourceOfColors(object, _) => object,
                ShieldFilter::DealsBack(rider) => {
                    if rider.source() == spell {
                        *rider = rider.with_source(permanent);
                    }
                    continue;
                }
                ShieldFilter::ByObject(rider) => {
                    if rider.target() == spell {
                        *rider = rider.with_target(permanent);
                    }
                    continue;
                }
                ShieldFilter::SourceDealsToPlayer(rider) => {
                    if rider.source() == spell {
                        *rider = rider.with_source(permanent);
                    }
                    continue;
                }
                ShieldFilter::SourceDealsTo(rider) => {
                    if rider.source() == spell {
                        *rider = rider.with_source(permanent);
                    }
                    continue;
                }
                ShieldFilter::Any
                | ShieldFilter::CreatedBy(_)
                | ShieldFilter::Targeting { .. }
                | ShieldFilter::FromObject(_)
                | ShieldFilter::Permanents(_)
                | ShieldFilter::OtherPermanents(_)
                | ShieldFilter::Sources(_)
                | ShieldFilter::Then(_)
                | ShieldFilter::Linked(_)
                | ShieldFilter::Reflects(_)
                | ShieldFilter::DealsTo(_)
                | ShieldFilter::DealsToPlayer(_)
                | ShieldFilter::Follows(_)
                | ShieldFilter::OfColor(_)
                | ShieldFilter::InCombatWith(..)
                | ShieldFilter::OfCreatureType(_) => continue,
            };
            if *source == spell {
                *source = permanent;
            }
        }
    }

    /// Whether a prevention shield is on any player or permanent: one AND, which is all that
    /// damage in a game with no shield pays for them.
    #[inline]
    pub fn has_prevention_shields(&self) -> bool {
        !self.effects.of(Kinds::PREVENTION).is_empty()
    }

    /// Whether damage from `source` to a permanent of `player` uses up a shield that they share with
    /// their permanents ([`ShieldScope::ToYours`]), if it is `preventable`, or a redirection of the
    /// next damage to any of them ([`vellum_card::Rewrite::RedirectNext`]), not to one named object.
    pub fn shares_a_shield(&self, player: Seat, source: ObjectRef<L>, preventable: bool) -> bool {
        (self.effects.of(Kinds::PREVENTION | Kinds::DAMAGE).iter()).any(|e| {
            if let Payload::Damage(effect) = e.payload {
                return effect.is_shared_by(player, source);
            }
            preventable
                && e.affected == Affects::Player(player)
                && matches!(e.payload, Payload::Prevent(shield) if shield.scope == ShieldScope::ToYours)
        })
    }

    /// The shields that match this damage's recipient, source and combat status, in the
    /// order they began. The rules check the source's properties separately, and read
    /// the filter of each [`ShieldFilter::Permanents`] and [`ShieldFilter::OtherPermanents`] and the
    /// object of each [`ShieldFilter::ByObject`], which is among them whatever permanent the damage
    /// would be dealt to or by. So is each shield of [`ShieldScope::ToYours`].
    pub fn shields_for(
        &self,
        recipient: Subject<L>,
        source: ObjectRef<L>,
        combat: bool,
    ) -> impl Iterator<Item = ShieldAt<L>> + '_ {
        let recipient = recipient.stored();
        let source = Subject::Object(source).stored();
        self.effects
            .of(Kinds::PREVENTION)
            .iter()
            .enumerate()
            .filter_map(move |(at, e)| match e.payload {
                Payload::Prevent(shield)
                    if shield.scope == ShieldScope::ToYours
                        || match shield.filter {
                            ShieldFilter::Permanents(_)
                            | ShieldFilter::OtherPermanents(_)
                            | ShieldFilter::ByObject(_)
                            | ShieldFilter::InCombatWith(..)
                            | ShieldFilter::Follows(ShieldFollow::GainLife(_))
                            | ShieldFilter::Reflects(_)
                            | ShieldFilter::Linked(_) => shield.scope.matches(true, true, combat),
                            ShieldFilter::Any
                            | ShieldFilter::CreatedBy(_)
                            | ShieldFilter::Targeting { .. }
                            | ShieldFilter::Source(_)
                            | ShieldFilter::SourceOfColors(..)
                            | ShieldFilter::FromObject(_)
                            | ShieldFilter::Sources(_)
                            | ShieldFilter::OfColor(_)
                            | ShieldFilter::OfCreatureType(_)
                            | ShieldFilter::DealsTo(_)
                            | ShieldFilter::DealsToPlayer(_)
                            | ShieldFilter::DealsBack(_)
                            | ShieldFilter::SourceDealsTo(_)
                            | ShieldFilter::SourceDealsToPlayer(_)
                            | ShieldFilter::Follows(
                                ShieldFollow::Counters { .. }
                                | ShieldFollow::CountersOfDamage { .. }
                                | ShieldFollow::GainLifeBy(_),
                            )
                            | ShieldFilter::Then(_) => shield.scope.matches(
                                e.affected == recipient,
                                e.affected == source,
                                combat,
                            ),
                        } && (!shield.scope.is_to_players()
                            || matches!(recipient, Affects::Player(_))) =>
                {
                    Some(ShieldAt {
                        at,
                        source: e.source,
                        timestamp: e.timestamp,
                        player: if let Affects::Player(player) = e.affected {
                            Some(player)
                        } else {
                            None
                        },
                        shield,
                    })
                }
                Payload::Layer(_)
                | Payload::Move(_)
                | Payload::Rule(_)
                | Payload::RuleBy(..)
                | Payload::RuleWith(..)
                | Payload::RuleAmong(..)
                | Payload::Cast(_)
                | Payload::CastExiledWith(_)
                | Payload::Cost(_)
                | Payload::Regeneration(_)
                | Payload::Prevent(_)
                | Payload::Copy(_)
                | Payload::CopiedInherited(..)
                | Payload::EntryChoice(_)
                | Payload::Text(_)
                | Payload::RulesText(_)
                | Payload::RuleWords(..)
                | Payload::Control(..)
                | Payload::ExtraTurn(..)
                | Payload::InPhase(..)
                | Payload::Damage(_)
                | Payload::EntersWith(..)
                | Payload::EntersWithBy(_)
                | Payload::Replacing(_)
                | Payload::ReplacingAbout(..)
                | Payload::ReplacingFor(..)
                | Payload::NextDraw(_)
                | Payload::NextLoss(_)
                | Payload::OneTime(_)
                | Payload::DamageSource(_)
                | Payload::DamageToPlayer(..)
                | Payload::DamageBy(..)
                | Payload::TurnFact(_)
                | Payload::SpellCast(..)
                | Payload::SpellResolved(_)
                | Payload::CardAbility(..)
                | Payload::CardBarred
                | Payload::CardJumpStart
                | Payload::CardEscape(_)
                | Payload::Sheet { .. }
                | Payload::Sticker { .. }
                | Payload::StickerHeir(_)
                | Payload::KnownSticker { .. }
                | Payload::Lingering(_)
                | Payload::CastOncePerType(..)
                | Payload::Mana(_) => None,
            })
    }

    /// Applies a consumable shield at `at` ([`ShieldAt::at`]) to `amount` damage and returns
    /// how much it prevented. A shield of an amount loses what it prevents ([CR 615.7]):
    /// "Preventing 1 damage reduces the remaining shield by 1." It ends once nothing is left
    /// of it, as a shield for the next event does after one ([CR 615.8]).
    ///
    /// [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157
    /// [CR 615.8]: https://yawgatog.com/resources/magic-rules/#R6158
    pub fn prevent_with(&mut self, at: usize, amount: L::Count) -> L::Count {
        let e = &mut self.effects.entries.as_mut_slice()[at];
        let Payload::Prevent(shield) = &mut e.payload else {
            panic!("no prevention shield at {at}");
        };
        let (prevented, left) = match shield.limit {
            ShieldLimit::All => return amount,
            ShieldLimit::Next(left) => {
                let prevented = amount.min(left);
                (prevented, left - prevented)
            }
            ShieldLimit::NextTime => (amount, L::Count::default()),
            ShieldLimit::NextTimeAllBut(dealt) => (amount - amount.min(dealt), L::Count::default()),
            ShieldLimit::NextTimeUpTo(most) => (amount.min(most), L::Count::default()),
            ShieldLimit::NextTimeHalf => {
                // Half of a number that `L` counts is one that it counts too.
                let half = L::Count::try_from_u64(amount.to_u64() / 2).unwrap_or(amount);
                (half, L::Count::default())
            }
        };
        if left > L::Count::default() {
            shield.limit = ShieldLimit::Next(left);
            return prevented;
        }
        self.end_entry(at);
        prevented
    }

    /// Has each shield that prevents damage caused by a spell or ability which targets its permanent
    /// ([`ShieldFilter::Targeting`]) apply if that permanent is among `targets`, and no other of them,
    /// and returns the permanents whose shields applied before. The rules say what a spell or ability
    /// targets as it begins to resolve, and say what was returned once it is done.
    #[cold]
    #[inline(never)]
    pub fn wake_targeting_shields(
        &mut self,
        targets: &dyn Fn(ObjectRef<L>) -> bool,
    ) -> Vec<ObjectRef<L>> {
        let mut before = Vec::new();
        if self.effects.kinds.0 & Kinds::PREVENTION == 0 {
            return before;
        }
        for e in self.effects.entries.as_mut_slice() {
            if let Payload::Prevent(shield) = &mut e.payload
                && let ShieldFilter::Targeting { resolving } = &mut shield.filter
                && let Some(object) = e.affected.as_object()
            {
                if *resolving {
                    before.push(object);
                }
                *resolving = targets(object);
            }
        }
        before
    }

    /// Ends the entry at `at` in the store.
    pub(super) fn end_entry(&mut self, at: usize) {
        // `end` visits the entries in order, so counting them finds this one.
        let seen = std::cell::Cell::new(0);
        let done = self.effects.end(|_: &ContinuousEffect<L>| {
            let i = seen.replace(seen.get() + 1);
            i != at
        });
        self.settle_ended(done);
    }
}

impl<L: Layout> ContinuousEffect<L> {
    /// The object whose own damage a shield about the others does not prevent. It is no source that
    /// the shield is against, so [`Self::objects_of_shield`] leaves it out.
    pub(super) fn left_out_by_shield(&self) -> Option<ObjectRef<L>> {
        if let Payload::Prevent(Shield {
            filter: ShieldFilter::OtherPermanents(but),
            ..
        }) = self.payload
        {
            Some(but.object())
        } else {
            None
        }
    }

    /// The objects a prevention shield names besides the one it is on and the spell that made it:
    /// the source of damage it is against, and the permanent its spell deals damage to. An effect
    /// that redirects damage names only the source it is about.
    pub(super) fn objects_of_shield(&self) -> [Option<ObjectRef<L>>; 2] {
        if let Payload::Damage(damage) = self.payload {
            return [damage.from(), None];
        }
        let Payload::Prevent(Shield { filter, .. }) = self.payload else {
            return [None, None];
        };
        let source = match filter {
            ShieldFilter::Source(chosen) => Some(chosen.object()),
            ShieldFilter::FromObject(source) | ShieldFilter::SourceOfColors(source, _) => {
                Some(source)
            }
            ShieldFilter::ByObject(rider) => Some(rider.target()),
            ShieldFilter::InCombatWith(_, with) => Some(with),
            ShieldFilter::SourceDealsToPlayer(rider) => Some(rider.source()),
            ShieldFilter::DealsBack(rider) => Some(rider.source()),
            ShieldFilter::SourceDealsTo(rider) => Some(rider.source()),
            ShieldFilter::Any
            | ShieldFilter::CreatedBy(_)
            | ShieldFilter::Targeting { .. }
            | ShieldFilter::Permanents(_)
            | ShieldFilter::OtherPermanents(_)
            | ShieldFilter::Sources(_)
            | ShieldFilter::OfColor(_)
            | ShieldFilter::Follows(_)
            | ShieldFilter::OfCreatureType(_)
            | ShieldFilter::Then(_)
            | ShieldFilter::Linked(_)
            | ShieldFilter::Reflects(_)
            | ShieldFilter::DealsTo(_)
            | ShieldFilter::DealsToPlayer(_) => None,
        };
        [source, filter.dealing().and_then(|(_, target)| target)]
    }
}
