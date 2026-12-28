//! The object a card in exile was exiled with ([`Memo::ExiledWith`]) or until
//! ([`Memo::ExiledUntil`]), a permanent was put onto the battlefield with
//! ([`Memo::PutOntoBattlefieldWith`]), or a card went to exile together with
//! ([`Memo::ExiledFromPileOf`]): its slot and which of the slot's objects it was.
//!
//! The interpreter reads it to find the objects an ability of that object refers to.
//!
//! Implements: none. Names the object for the rules' linked abilities to read.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::SlotId;
use crate::layout::{Layout, Number as _, Queue};
use crate::object::ObjectRef;
use crate::relayout::slot;
use crate::table::{Capability, GameTable};

use super::{Kinds, Memo};

/// One object, by its slot and the low byte of its incarnation: a memo has room for a
/// byte beside the slot (the store's entry is at most 4 bytes), not for the whole
/// incarnation.
///
/// The slot alone would name whichever object is in it now. A card exiled with Knowledge
/// Pool stays exiled with that Pool after it leaves the battlefield and returns, and an
/// ability of the old Pool still on the stack refers to the cards it exiled and not to those
/// the new Pool exiles (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)):
/// "An object that moves from one zone to another becomes a new object with no memory of, or
/// relation to, its previous existence." The ability still exists without its source (see
/// [CR 113.7a](https://yawgatog.com/resources/magic-rules/#R1137a)): "Once activated or
/// triggered, an ability exists on the stack independently of its source."
///
/// A byte repeats every 256 incarnations of a slot. When a new object arrives in a slot, the
/// links whose byte is that object's end ([`crate::state::State::forget_links_to`]), so a
/// link never names an object it did not come from. An ability of an object 256 objects ago
/// in the same slot would lose its cards, which no game reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Link<L: Layout = crate::layout::Small> {
    /// The slot of the object the memo names.
    pub slot: L::Slot,
    generation: u8,
}

/// The incarnation's low byte. The truncation is the point: see [`Link`].
#[inline]
const fn generation(incarnation: u16) -> u8 {
    incarnation.to_le_bytes()[0]
}

impl<L: Layout> Link<L> {
    /// A link to `object`.
    #[inline]
    pub fn to(object: ObjectRef<L>) -> Self {
        Link {
            slot: object.slot,
            generation: generation(object.incarnation),
        }
    }

    /// Whether it is a link to `object`.
    #[inline]
    pub fn is(self, object: ObjectRef<L>) -> bool {
        self == Link::to(object)
    }

    /// Whether a link to an object of this incarnation in the same slot would equal this one.
    #[inline]
    pub(super) fn shares_generation(self, incarnation: u16) -> bool {
        self.generation == generation(incarnation)
    }

    /// The link as one number, for a filter to take as its X
    /// ([`crate::filter::object_as_x`]): the slot plus one in the low 16 bits, which hold every
    /// slot of either layout, and the incarnation's byte above them. Never 0.
    pub(crate) fn as_x(self) -> u32 {
        let slot = u16::try_from(self.slot.index() + 1).expect("a slot fits in 16 bits");
        u32::from(slot) | u32::from(self.generation) << 16
    }

    /// The link `x` stands for ([`Link::as_x`]), or none for 0.
    pub(super) fn of_x(x: u32) -> Option<Self> {
        let [low, high, generation, _] = x.to_le_bytes();
        let index = usize::from(u16::from_le_bytes([low, high])).checked_sub(1)?;
        Some(Link {
            slot: L::Slot::from_index(index),
            generation,
        })
    }

    /// The link in layout `M`: the same slot number and incarnation.
    pub(super) fn relayout<M: Layout>(self) -> Link<M> {
        Link {
            slot: slot(self.slot),
            generation: self.generation,
        }
    }
}

/// The slot and the generation, as a derived `Hash` would. A canonical hash reads the
/// generation as how long ago it was current, as it does an [`ObjectRef`]'s incarnation
/// ([`crate::repeats`]).
impl<L: Layout> std::hash::Hash for Link<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.slot.hash(h);
        let ago = crate::repeats::reference(self.slot.index(), u16::from(self.generation));
        generation(ago).hash(h);
    }
}

/// How an object an ability moved is linked to the ability's source, for the source's other
/// abilities to find it by (see CR 607.2a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkKind {
    /// A card in exile is "exiled with" the source ([`Memo::ExiledWith`]).
    ExiledWith,
    /// A card in exile until the source leaves the battlefield ([`Memo::ExiledUntil`]).
    ExiledUntil,
    /// A permanent was put onto the battlefield with the source
    /// ([`Memo::PutOntoBattlefieldWith`]).
    PutOntoBattlefieldWith,
    /// A permanent the source assimilated ([`Memo::AssimilatedWith`]).
    AssimilatedWith,
    /// A creature tapped to convoke the spell, or the permanent it became ([`Memo::Convoked`]).
    Convoked,
    /// The card in exile last chosen for the source ([`Memo::LastChosenBy`]).
    LastChosen,
    /// A token created for the card in exile ([`Memo::ExiledFor`]).
    ExiledFor,
    /// A permanent was attached to the source as it left the battlefield
    /// ([`Memo::WasAttachedTo`]).
    WasAttachedTo,
    /// A permanent the source chose as it entered ([`Memo::ChosenAsEntered`]).
    ChosenAsEntered,
    /// A Vehicle the source was tapped to crew this turn ([`Memo::CrewedBy`]).
    Crewed,
    /// The card one manifest dread put into the graveyard with the source
    /// ([`Memo::BuriedWith`]).
    Buried,
    /// A creature was tapped to crew or saddle the source this turn ([`Memo::Mounted`]).
    Mounted,
    /// A permanent the source dealt damage to this turn ([`Memo::DamagedBy`]).
    Damaged,
    /// A resolving spell whose every target is the source ([`Memo::SoleTarget`]).
    SoleTarget,
    /// A card exiled face down in the same event as another ([`Memo::ExiledFaceDownWith`]).
    ExiledFaceDown,
    /// A card in exile encoded on the source ([`Memo::EncodedOn`]).
    EncodedOn,
    /// A card in exile haunting the source ([`Memo::Haunts`]).
    Haunts,
}

impl LinkKind {
    /// The bit of the memo's kind.
    #[inline]
    fn kinds(self) -> u32 {
        match self {
            LinkKind::ExiledWith
            | LinkKind::LastChosen
            | LinkKind::ExiledFor
            | LinkKind::EncodedOn
            | LinkKind::Haunts => Kinds::EXILED_WITH,
            LinkKind::ExiledUntil => Kinds::EXILED_UNTIL,
            LinkKind::PutOntoBattlefieldWith | LinkKind::AssimilatedWith => Kinds::PUT_WITH,
            LinkKind::Convoked
            | LinkKind::Crewed
            | LinkKind::Mounted
            | LinkKind::Damaged
            | LinkKind::SoleTarget
            | LinkKind::WasAttachedTo
            | LinkKind::ChosenAsEntered
            | LinkKind::ExiledFaceDown
            | LinkKind::Buried => Kinds::CONVOKED,
        }
    }
}

impl<L: Layout> Memo<L> {
    /// The slot it names beside the object that remembers it: what exiled the card. A
    /// kind that names one has its bit in [`Kinds::NAMING`], which the store's invariant
    /// holds it to.
    #[inline]
    pub(super) fn names(self) -> Option<L::Slot> {
        if let Memo::Prepared(copy) = self {
            copy
        } else if let Memo::PartOf(of) = self {
            Some(of)
        } else if let Memo::GrantedReplicate(_, giver) = self {
            giver
        } else {
            self.link().map(|link| link.slot)
        }
    }

    /// The link it holds to another object, which may have left its slot since.
    #[inline]
    #[allow(clippy::too_many_lines, reason = "one exhaustive match over the memos")]
    pub(super) fn link(self) -> Option<Link<L>> {
        match self {
            Memo::Paid(_)
            | Memo::X(_)
            | Memo::Chosen(_)
            | Memo::SecretChoice { .. }
            | Memo::FaceUnderCopy(_)
            | Memo::NotedLife(_)
            | Memo::NotedType(_)
            | Memo::NotedMana(_)
            | Memo::LinkedPlayer(_)
            | Memo::Really(_)
            | Memo::PhasedOutUnder(_)
            | Memo::ControlledBy(_)
            | Memo::ExileViewers(_)
            | Memo::FaceDownUnder(_)
            | Memo::Morphed
            | Memo::TurnsUpWhenUsed
            | Memo::DamageTaken(_)
            | Memo::Damaged
            | Memo::NoncombatDamaged
            | Memo::CombatDamagedCreature
            | Memo::Resolutions(..)
            | Memo::AbilityUsedThisTurn(_)
            | Memo::AbilityTriggered { .. }
            | Memo::CastFromGraveyard(_)
            | Memo::Cast
            | Memo::ClassLevel(_)
            | Memo::CombatBand(_)
            | Memo::Solved
            | Memo::Sector(_)
            | Memo::Monstrous
            | Memo::AttackedBattle
            | Memo::DealtCombatDamage
            | Memo::Marks(_)
            | Memo::Modes(_)
            | Memo::ColorsSpent(_)
            | Memo::ManaSpent(_)
            | Memo::ColorSpent(_, _)
            | Memo::ManaSpentFrom(_, _)
            | Memo::ConvokedBy(_)
            | Memo::DelvedKeywords(_)
            | Memo::DelvedHexproof(_)
            | Memo::Drawn
            | Memo::CostAttackedPlayer(_)
            | Memo::RingBearer(_)
            | Memo::Protector(_)
            | Memo::PairedUnder(_)
            | Memo::Manifested
            | Memo::CraftMaterial
            | Memo::TurnedFaceDown
            | Memo::CastFrom(_)
            | Memo::EnteredFrom(_)
            | Memo::Spliced(_)
            | Memo::Kicked(_)
            | Memo::Devoured(_)
            | Memo::DevouredMatching(_)
            | Memo::Mutated(_)
            | Memo::GiftTo(_)
            | Memo::AbilityUsedOnce(_)
            | Memo::ModeChosen { .. }
            | Memo::ModeChosenThisTurn { .. }
            | Memo::Holds(_)
            | Memo::DiscardedOn { .. }
            | Memo::LorePutBy(_)
            | Memo::TargetedBy(_)
            | Memo::LoyaltyExtra(_)
            | Memo::Doors(_)
            | Memo::TributePaid
            | Memo::CastRank(..)
            | Memo::CastOrdinal(..)
            | Memo::FirstCast(..)
            | Memo::PutIntoGraveyardThisCombat
            | Memo::BlockedThisTurn
            | Memo::CameUnderControlThisTurn
            | Memo::DeclaredThisCombat
            | Memo::PutIntoGraveyardThisTurn(_)
            | Memo::CombatDamaged(_)
            | Memo::AttackedOrBlockedSinceUpkeep(_)
            | Memo::Attacks(..)
            | Memo::Met(..)
            | Memo::EnteredSinceTurnOf(_)
            | Memo::FirstEntry(..)
            | Memo::FirstEntryLastTurn(..)
            | Memo::HeldAsCast(_)
            | Memo::AmountAsCast(..)
            | Memo::CrewedByKinds(_)
            | Memo::SpellTakenFrom(_)
            | Memo::ExiledBy(_)
            | Memo::ExiledThisTurnBy(_)
            | Memo::PhyrexianLife(_)
            | Memo::PaidCounters(..)
            | Memo::GrantedReplicate(..)
            | Memo::GrantedReplicateCost(..)
            | Memo::GrantedReplicateLife(_)
            | Memo::Prepared(_)
            | Memo::PartOf(_) => None,
            Memo::ExiledWith(link)
            | Memo::LastChosenBy(link)
            | Memo::ExiledFor(link)
            | Memo::EncodedOn(link)
            | Memo::Haunts(link)
            | Memo::PutOntoBattlefieldWith(link)
            | Memo::AssimilatedWith(link)
            | Memo::CreatedBy(link)
            | Memo::ExiledUntil(link)
            | Memo::PhasedOutUntil(link)
            | Memo::ExiledFromPileOf(link)
            | Memo::Convoked(link)
            | Memo::WasAttachedTo(link)
            | Memo::ChosenAsEntered(link)
            | Memo::CrewedBy(link)
            | Memo::BuriedWith(link)
            | Memo::ExiledFaceDownWith(link)
            | Memo::Mounted(link)
            | Memo::DamagedBy(link)
            | Memo::ReturnSource(link)
            | Memo::SoleTarget(link)
            | Memo::EmblemOf(link)
            | Memo::WasBlocking(link)
            | Memo::BlockedEarlierBy(link)
            | Memo::InBlockThisTurnWith(link)
            | Memo::WasBlockedBy(link)
            | Memo::CostAttackedPlaneswalker(link)
            | Memo::PairedWith(link)
            | Memo::ReducedWith(link) => Some(link),
        }
    }

    /// The memo of an object linked to `source` as `kind` says.
    #[inline]
    pub fn linked(kind: LinkKind, source: ObjectRef<L>) -> Self {
        let link = Link::to(source);
        match kind {
            LinkKind::ExiledWith => Memo::ExiledWith(link),
            LinkKind::ExiledUntil => Memo::ExiledUntil(link),
            LinkKind::PutOntoBattlefieldWith => Memo::PutOntoBattlefieldWith(link),
            LinkKind::AssimilatedWith => Memo::AssimilatedWith(link),
            LinkKind::Convoked => Memo::Convoked(link),
            LinkKind::Crewed => Memo::CrewedBy(link),
            LinkKind::Buried => Memo::BuriedWith(link),
            LinkKind::ExiledFaceDown => Memo::ExiledFaceDownWith(link),
            LinkKind::Mounted => Memo::Mounted(link),
            LinkKind::Damaged => Memo::DamagedBy(link),
            LinkKind::SoleTarget => Memo::SoleTarget(link),
            LinkKind::LastChosen => Memo::LastChosenBy(link),
            LinkKind::ExiledFor => Memo::ExiledFor(link),
            LinkKind::EncodedOn => Memo::EncodedOn(link),
            LinkKind::Haunts => Memo::Haunts(link),
            LinkKind::WasAttachedTo => Memo::WasAttachedTo(link),
            LinkKind::ChosenAsEntered => Memo::ChosenAsEntered(link),
        }
    }
}

impl<L: Layout> crate::state::State<L> {
    /// The original source of a spell's delayed return, even after that source
    /// leaves (see CR 603.7e). A stored link is less than 256 incarnations old:
    /// [`Self::forget_links_to`] removes it before its generation can repeat.
    pub fn return_source(&self, spell: L::Slot) -> Option<ObjectRef<L>> {
        self.memos(spell).iter().find_map(|memo| {
            let Memo::ReturnSource(link) = memo else {
                return None;
            };
            let mut source = self.object_ref(link.slot);
            let age = generation(source.incarnation).wrapping_sub(link.generation);
            source.incarnation -= u16::from(age);
            Some(source)
        })
    }

    /// The permanent chosen as `maker` entered, if still present (see CR 607.2d).
    pub fn chosen_as_entered(&self, maker: L::Slot) -> Bitboard<L::Slot> {
        self.linked(LinkKind::ChosenAsEntered, self.object_ref(maker)) & self.permanents().slots()
    }

    /// The objects linked to `source` as `kind` says: the cards exiled with it, or the
    /// permanents put onto the battlefield with it (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." Kept after that object has left its
    /// zone, and never those of a new object in its slot ([`Link`]). With no object in the
    /// game linked this way, one AND.
    #[inline]
    pub fn linked(&self, kind: LinkKind, source: ObjectRef<L>) -> Bitboard<L::Slot> {
        (self.memos).remembering(kind.kinds(), Memo::linked(kind, source))
    }

    /// The cards in exile that were exiled with the permanent that gave the emblem in `slot` as it
    /// entered ([`Memo::EmblemOf`]), also once that permanent has left (see [CR 607.2a]): the emblem
    /// "refers only to cards in the exile zone that were put there as a result of an instruction to
    /// exile them in the first ability". Empty for an emblem that nothing gave so.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    #[cold]
    #[inline(never)]
    pub fn exiled_with_giver(&self, emblem: L::Slot) -> Bitboard<L::Slot> {
        let giver = (self.memos.of(Kinds::CONVOKED).iter()).find_map(|e| {
            if let Memo::EmblemOf(giver) = e.memo {
                (e.slot == emblem).then_some(giver)
            } else {
                None
            }
        });
        giver.map_or(Bitboard::EMPTY, |giver| {
            (self.memos).remembering(Kinds::EXILED_WITH, Memo::ExiledWith(giver))
        })
    }

    /// Whether every target of the resolving instant or sorcery `spell` is `object`
    /// ([`Memo::SoleTarget`]). With no spell that remembers its target, one AND.
    #[inline]
    pub fn is_sole_target(&self, spell: ObjectRef<L>, object: ObjectRef<L>) -> bool {
        self.is_current(spell)
            && (self.memos).has(
                LinkKind::SoleTarget.kinds(),
                spell.slot,
                Memo::linked(LinkKind::SoleTarget, object),
            )
    }

    /// Whether the creature in `slot` crewed or saddled this turn the object `x` stands for
    /// ([`crate::filter::object_as_x`]). With no such creature in the game, one AND.
    pub(crate) fn mounted(&self, slot: L::Slot, x: u32) -> bool {
        Link::of_x(x).is_some_and(|mount| {
            (self.memos).has(LinkKind::Mounted.kinds(), slot, Memo::Mounted(mount))
        })
    }

    /// How many creatures crewed the Vehicle in `slot` this turn ([`Memo::CrewedBy`]), wherever
    /// they are now. With no such memo in the game, one AND.
    pub fn crewers(&self, slot: L::Slot) -> u8 {
        let crews = (self.memos.of(LinkKind::Crewed.kinds()).iter())
            .filter(|e| e.slot == slot && matches!(e.memo, Memo::CrewedBy(_)));
        u8::try_from(crews.count()).unwrap_or(u8::MAX)
    }

    /// The kinds of creature that crewed the Vehicle in `slot` this turn
    /// ([`Memo::CrewedByKinds`]). With no such memo in the game, one AND.
    pub fn crewer_kinds(&self, slot: L::Slot) -> L::Count {
        (self.memos)
            .find(LinkKind::Crewed.kinds(), slot, |memo| {
                if let Memo::CrewedByKinds(kinds) = memo {
                    Some(kinds)
                } else {
                    None
                }
            })
            .unwrap_or_default()
    }

    /// Adds `kinds`, those of a creature just tapped to crew the Vehicle in `slot`, to the ones
    /// it remembers ([`Memo::CrewedByKinds`]). A creature of no kind leaves nothing.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn remember_crewer_kinds(
        &mut self,
        slot: L::Slot,
        kinds: L::Count,
    ) -> Result<(), crate::fixed::Full> {
        if kinds.is_zero() {
            return Ok(());
        }
        for e in self.memos.entries.as_mut_slice() {
            if e.slot == slot
                && let Memo::CrewedByKinds(before) = &mut e.memo
            {
                *before = L::Count::try_from_i64(before.to_i64() | kinds.to_i64())
                    .ok_or(crate::fixed::Full::here())?;
                return Ok(());
            }
        }
        self.remember(slot, Memo::CrewedByKinds(kinds))
    }

    /// Has the permanent in `slot` remember that it was attached to `host`, which is about to
    /// leave the battlefield ([`Memo::WasAttachedTo`]). Remembering it twice does nothing more.
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    pub fn remember_host(
        &mut self,
        slot: L::Slot,
        host: ObjectRef<L>,
    ) -> Result<(), crate::fixed::Full> {
        let memo = Memo::linked(LinkKind::WasAttachedTo, host);
        if self.memos.has(LinkKind::WasAttachedTo.kinds(), slot, memo) {
            return Ok(());
        }
        self.remember(slot, memo)
    }

    /// Whether a permanent may remember a host that left ([`Memo::WasAttachedTo`]): false when
    /// no memo of that memo's kind is live.
    #[inline]
    pub(crate) fn remembers_hosts(&self) -> bool {
        !(self.memos.of(LinkKind::WasAttachedTo.kinds())).is_empty()
    }

    /// The object the permanent in `slot` was last attached to as that object left the
    /// battlefield ([`Memo::WasAttachedTo`]). With no such memo in the game, one AND.
    #[inline]
    pub(crate) fn former_host(&self, slot: L::Slot) -> Option<Link<L>> {
        (self.memos.of(LinkKind::WasAttachedTo.kinds()).iter())
            .rev()
            .filter(|e| e.slot == slot)
            .find_map(|e| {
                if let Memo::WasAttachedTo(host) = e.memo {
                    Some(host)
                } else {
                    None
                }
            })
    }

    /// The cards in exile that an ability of `source` exiled, for good or until `source` leaves
    /// the battlefield: "each card exiled with this artifact" (see
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)), as the abilities of
    /// `source`'s own card mean it ([`State::exiled_with_read_by`]).
    #[inline]
    pub fn exiled_with(&self, t: &GameTable, source: ObjectRef<L>) -> Bitboard<L::Slot> {
        let (card, _) = self.definition(source.slot).record(t);
        self.exiled_with_read_by(t, card, source)
    }

    /// [`State::exiled_with`] as an ability of `card` that `source` has means it: `card` is
    /// another than `source`'s own where an effect gave `source` the ability.
    #[inline]
    pub fn exiled_with_read_by(
        &self,
        t: &GameTable,
        card: L::Card,
        source: ObjectRef<L>,
    ) -> Bitboard<L::Slot> {
        if t.can(Capability::LinksTokens)
            && let Some(cards) = self.exiled_for_token(t, card, source)
        {
            return cards;
        }
        self.referred_to(t, card, self.exiled_by_abilities_of(source))
    }

    /// The cards in exile that an ability of `source` exiled, for good or until `source` leaves
    /// the battlefield. A card that another object's ability exiled until `source` leaves
    /// ([`vellum_card::Bring::ExileUntilLeaves`]) is exiled with that object, whose memo it also
    /// has, and not with `source` (see [CR 607.2a]).
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    #[inline]
    pub(crate) fn exiled_by_abilities_of(&self, source: ObjectRef<L>) -> Bitboard<L::Slot> {
        let with = self.linked(LinkKind::ExiledWith, source);
        let until = self.linked(LinkKind::ExiledUntil, source);
        if until.is_empty() {
            with
        } else {
            with | self.not_exiled_with_another(until)
        }
    }

    /// The cards of `until`, what was exiled until a permanent leaves, that say no object exiled them
    /// for good or for another's leaving. A token, which stays in exile until state-based actions are
    /// next checked, is no card. Out of line: only a game with such a card comes here.
    #[cold]
    #[inline(never)]
    fn not_exiled_with_another(&self, until: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
        self.only_cards(until).filter(|slot| {
            !(self.memos.of(Kinds::EXILED_WITH).iter())
                .any(|e| e.slot == slot && matches!(e.memo, Memo::ExiledWith(_)))
        })
    }

    /// The cards that `source`, a token, was created for ([`Memo::ExiledFor`]), where `card` is the
    /// one whose effect created tokens so and gave them the ability that asks
    /// ([`vellum_card::KeywordEffect::LinkExiled`]). That ability means those cards alone, and any
    /// other ability of the token none of them (see [CR 607.5]): "If an object acquires a pair of
    /// linked abilities as part of the same effect, the abilities will be similarly linked to one
    /// another on that object".
    ///
    /// [CR 607.5]: https://yawgatog.com/resources/magic-rules/#R6075
    #[cold]
    #[inline(never)]
    fn exiled_for_token(
        &self,
        t: &GameTable,
        card: L::Card,
        source: ObjectRef<L>,
    ) -> Option<Bitboard<L::Slot>> {
        let links = (t.def(card).faces.iter()).any(|face| {
            face.abilities
                .iter()
                .any(vellum_card::Ability::links_exiled)
        });
        links.then(|| self.linked(LinkKind::ExiledFor, source))
    }

    /// Those of `linked`, cards exiled with an object, that an ability of `card` refers to.
    /// Where the card has craft they are "the exiled cards used to craft it" (see
    /// [CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "This refers to
    /// cards in exile that were exiled to pay the activation cost of the craft ability that put
    /// this permanent onto the battlefield." So a card the object exiled by an ability that
    /// another card gave it is not one. The abilities another card gave it are linked to each
    /// other (see CR 607.5), and refer to what they exiled, never to the materials. With no
    /// card linked, one test.
    #[inline]
    pub fn referred_to(
        &self,
        t: &GameTable,
        card: L::Card,
        linked: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        if linked.is_empty() {
            linked
        } else {
            self.materials_of(t, card, linked)
        }
    }

    /// The rare path of [`State::referred_to`], out of line.
    #[cold]
    #[inline(never)]
    fn materials_of(
        &self,
        t: &GameTable,
        card: L::Card,
        linked: Bitboard<L::Slot>,
    ) -> Bitboard<L::Slot> {
        let crafts = (t.def(card).faces.iter())
            .any(|face| face.abilities.iter().any(vellum_card::Ability::is_craft));
        let materials = (self.memos).remembering(Kinds::EXILED_WITH, Memo::CraftMaterial);
        if crafts {
            linked & materials
        } else {
            linked & !materials
        }
    }

    /// Makes the card in `card`, which is in exile, the last one chosen for `source`, in place
    /// of the one before ([`Memo::LastChosenBy`]). The layer results are stale if a lending
    /// ability reads it ([`vellum_card::LentFrom::LastChosen`]).
    ///
    /// # Errors
    ///
    /// If the memo store has no room.
    #[cold]
    #[inline(never)]
    pub fn choose_last(
        &mut self,
        card: L::Slot,
        source: ObjectRef<L>,
    ) -> Result<(), crate::fixed::Full> {
        let memo = Memo::linked(LinkKind::LastChosen, source);
        let done = (self.memos).end(|e| {
            e.memo != memo && !(e.slot == card && matches!(e.memo, Memo::LastChosenBy(_)))
        });
        self.settle_ended(done);
        self.remember(card, memo)
    }

    /// The objects that memos name now ([`Memo::names`]). A link to an object that has left its
    /// slot stays with whatever remembers it and names nothing in that slot, so the new object
    /// there is not among them (see CR 400.7).
    pub(crate) fn named_by_memos(&self) -> Bitboard<L::Slot> {
        (self.memos.of(Kinds::NAMING).iter())
            .filter(|e| (e.memo.link()).is_none_or(|link| link.is(self.object_ref(link.slot))))
            .filter_map(|e| e.memo.names())
            .collect()
    }

    /// Ends the links to an earlier object in `slot` that would read as links to the new
    /// object arriving there, or to a freed token slot: the zone move calls it. The new object
    /// is not that object (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)).
    ///
    /// The cards exiled with an earlier object stay "exiled with" it
    /// (see [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second
    /// ability refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." The permanents an earlier Aura put
    /// onto the battlefield stay put there with it. An ability of that object still on the
    /// stack finds them, and the link names that object alone ([`Link`]). Only a link whose
    /// incarnation byte is the new object's ends, so that it cannot read as a link to the
    /// new object. With no card in the game linked either way, one AND.
    #[inline]
    pub(crate) fn forget_links_to(&mut self, slot: L::Slot) {
        if self.memos.kinds.0 & Kinds::LINKS != 0 {
            self.forget_links_to_slot(slot);
        }
    }

    /// The rare path of [`State::forget_links_to`], out of line.
    #[cold]
    #[inline(never)]
    fn forget_links_to_slot(&mut self, slot: L::Slot) {
        let incarnation = self.object(slot).incarnation;
        let done = self.memos.end(|e| {
            (e.memo.link())
                .is_none_or(|link| !(link.slot == slot && link.shares_generation(incarnation)))
        });
        self.settle_ended(done);
    }

    /// Re-points every [`Memo::Convoked`] naming `spell` at the `permanent` it resolved into.
    /// With no convoke memo in the game, one AND.
    #[inline]
    pub fn repoint_convoked(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::CONVOKED != 0 {
            self.repoint_convoked_of(spell, permanent);
        }
    }

    /// The rare path of [`State::repoint_convoked`], out of line.
    #[cold]
    #[inline(never)]
    fn repoint_convoked_of(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        let from = Memo::Convoked(Link::to(spell));
        let to = Memo::Convoked(Link::to(permanent));
        for e in self.memos.entries.as_mut_slice() {
            if e.memo == from {
                e.memo = to;
            }
        }
    }

    /// Re-points every [`Memo::ExiledWith`] naming `spell` at the `permanent` it resolved
    /// into: the cards exiled to pay its cost are exiled with that permanent
    /// (see [CR 607.2q](https://yawgatog.com/resources/magic-rules/#R6072q)): "The second ability
    /// refers only to cards exiled to pay the cost of the spell that became that permanent."
    /// With no card exiled with anything, one AND.
    #[inline]
    pub fn repoint_exiled_with(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::EXILED_WITH != 0 {
            self.repoint_exiled_with_of(spell, permanent);
        }
    }

    /// The rare path of [`State::repoint_exiled_with`], out of line.
    #[cold]
    #[inline(never)]
    fn repoint_exiled_with_of(&mut self, spell: ObjectRef<L>, permanent: ObjectRef<L>) {
        self.relink_exiled_of(Link::to(spell), permanent);
    }

    /// The link of a crafted card in exile to the permanent it was: craft's cost exiles its
    /// own permanent and links the card to it, as it links the materials (see
    /// [CR 702.167c](https://yawgatog.com/resources/magic-rules/#R702167c)): "This refers to
    /// cards in exile that were exiled to pay the activation cost of the craft ability that
    /// put this permanent onto the battlefield." No other card is exiled with an earlier
    /// object in its own slot. With no card exiled with anything, one AND.
    #[inline]
    pub fn crafted_from(&self, card: L::Slot) -> Option<Link<L>> {
        if self.memos.kinds.0 & Kinds::EXILED_WITH == 0 {
            return None;
        }
        self.memos(card).iter().find_map(|memo| {
            if let Memo::ExiledWith(link) = memo
                && link.slot == card
            {
                Some(link)
            } else {
                None
            }
        })
    }

    /// Moves every [`Memo::ExiledWith`] link to `from` to the object `to`: the materials of a
    /// crafted card are exiled with the permanent it returns as (see CR 702.167c), and the
    /// cards exiled to pay for a spell with the permanent the spell became
    /// ([`State::repoint_exiled_with`]). With no card exiled with anything, one AND.
    #[inline]
    pub fn relink_exiled(&mut self, from: Link<L>, to: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::EXILED_WITH != 0 {
            self.relink_exiled_of(from, to);
        }
    }

    /// Has every card exiled with `from` be exiled with `to` as well: a token that takes the
    /// abilities of "the exiled cards" shares them with the permanent whose cost exiled them
    /// (see [CR 607.2a]), and each of several such tokens shares them all.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    #[cold]
    #[inline(never)]
    pub fn share_exiled(&mut self, from: Link<L>, to: ObjectRef<L>) -> Result<(), Full> {
        let from = Memo::ExiledWith(from);
        let cards: Bitboard<L::Slot> = (self.memos.entries.as_slice().iter())
            .filter(|e| e.memo == from)
            .map(|e| e.slot)
            .collect();
        for slot in cards.iter() {
            self.remember(slot, Memo::ExiledWith(Link::to(to)))?;
        }
        Ok(())
    }

    /// The rare path of [`State::relink_exiled`], out of line.
    #[cold]
    #[inline(never)]
    fn relink_exiled_of(&mut self, from: Link<L>, to: ObjectRef<L>) {
        let (from, to) = (Memo::ExiledWith(from), Memo::ExiledWith(Link::to(to)));
        for e in self.memos.entries.as_mut_slice() {
            if e.memo == from {
                e.memo = to;
            }
        }
        // The permanent's own abilities may read the cards as the layers apply.
        if self.layers_read_linked() {
            self.flags.derived_dirty = true;
        }
    }

    /// The permanent chosen to be sacrificed for the emerge cost, or tapped for the harmonize
    /// cost, of `spell`, the spell being cast ([`Memo::ReducedWith`]). With no convoke, emerge
    /// or harmonize memo in the game, one AND.
    #[inline]
    pub fn chosen_for_reduction(&self, spell: ObjectRef<L>) -> Option<L::Slot> {
        if self.memos.kinds.0 & Kinds::CONVOKED == 0 {
            return None;
        }
        let chosen = (self.memos).remembering(Kinds::CONVOKED, Memo::ReducedWith(Link::to(spell)));
        chosen.iter().next()
    }

    /// Every permanent chosen to be sacrificed for the cost of `spell`, the spell being cast,
    /// where its cast may sacrifice any number of them: each has its [`Memo::ReducedWith`].
    #[inline]
    pub fn reductions_chosen(&self, spell: ObjectRef<L>) -> Bitboard<L::Slot> {
        if self.memos.kinds.0 & Kinds::CONVOKED == 0 {
            return Bitboard::EMPTY;
        }
        (self.memos).remembering(Kinds::CONVOKED, Memo::ReducedWith(Link::to(spell)))
    }

    /// Ends the [`Memo::ReducedWith`] naming `spell` once its creature is tapped for the
    /// harmonize cost: the creature stays, and nothing reads the memo after the cost is paid.
    #[cold]
    #[inline(never)]
    pub fn forget_reduced(&mut self, spell: ObjectRef<L>) {
        let target = Memo::ReducedWith(Link::to(spell));
        let done = self.memos.end(|e| e.memo != target);
        self.settle_ended(done);
    }

    /// Ends every [`Memo::Convoked`] naming `spell` when it leaves the stack without becoming
    /// a permanent. With no convoke memo in the game, one AND.
    #[inline]
    pub(crate) fn forget_convoked(&mut self, spell: ObjectRef<L>) {
        if self.memos.kinds.0 & Kinds::CONVOKED != 0 {
            self.forget_convoked_of(spell);
        }
    }

    /// The rare path of [`State::forget_convoked`], out of line.
    #[cold]
    #[inline(never)]
    fn forget_convoked_of(&mut self, spell: ObjectRef<L>) {
        let target = Memo::Convoked(Link::to(spell));
        let done = self.memos.end(|e| e.memo != target);
        self.settle_ended(done);
    }
}
