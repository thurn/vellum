//! Last-known information: what a permanent that left the battlefield was as it last existed
//! there, kept for the abilities that look back in time at it (see [CR 603.10a]): "Some
//! zone-change triggers look back in time. These are leaves-the-battlefield abilities". For
//! those, see [CR 603.10] says, "the game “looks back in time” to determine if those abilities
//! trigger, using the existence of those abilities and the appearance of objects immediately
//! prior to the event."
//!
//! Implements: none. Stores snapshots requested by the rules.
//!
//! Each row is keyed by the [`ObjectRef`] that left or phased out. A new incarnation is a new
//! object (see [CR 400.7]). The rules record a row when a trigger looks back at a leaving
//! permanent, an unresolved ability can copy or read its source ([`State::record_last_known`]),
//! or a source with deathtouch, lifelink, infect or wither stops being available
//! ([`State::record_damage_source`], see CR 702.2e). A waiting trigger, stack entry or delayed trigger reads a row by the
//! object it names ([`State::last_known`]). Rows that none of them name are forgotten between
//! priorities ([`State::forget_last_known`]).
//!
//! A second, smaller table keeps what a spell was as it left the stack without resolving,
//! for abilities that copy it or read what it was ([`DepartedSpell`]).
//!
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
//! [CR 603.10]: https://yawgatog.com/resources/magic-rules/#R60310
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007

use vellum_card::{Keywords, Zone};

use crate::bitboard::Bitboard;
use crate::counters::KnownCounters;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Number, Queue, Small};
use crate::object::{Derived, ObjectRef};
use crate::query::Copiable;
use crate::reference::{Permanent, Spell};
use crate::stack::TriggerInfo;
use crate::state::{AbilityTarget, StackEntry, State};
use crate::table::{Capability, GameTable};
use crate::trackers::Tracker;

mod lore;

/// The rows a [`Small`] game holds: a sweeper that kills more creatures with abilities that
/// look back than this stalls the game into [`crate::Large`], whose table grows.
pub const LAST_KNOWN: usize = 16;

/// A permanent's last layer results, counters, token status, copiable values and
/// attachment. For a source recorded outside the battlefield, the characteristics reflect
/// the effects that applied to it in that zone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LastKnown<L: Layout = Small> {
    pub(crate) references: KnownReferences<L>,
    pub derived: Derived<L>,
    pub counters: KnownCounters<L>,
    /// Whether it was a token and was saddled.
    pub flags: KnownFlags,
    pub copiable: Copiable<L>,
}

impl Copy for LastKnown<Small> {}

/// Keeping both slots together saves the two padding bytes between slots and incarnations
/// in two separate `ObjectRef` values in `Small`. The counter snapshot uses those bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KnownReferences<L: Layout> {
    slot: L::Slot,
    host: Option<L::Slot>,
    incarnation: u16,
    host_incarnation: u16,
}

impl<L: Layout> KnownReferences<L> {
    pub(crate) fn new(object: ObjectRef<L>, attached_to: Option<ObjectRef<L>>) -> Self {
        Self {
            slot: object.slot,
            host: attached_to.map(|r| r.slot),
            incarnation: object.incarnation,
            host_incarnation: attached_to.map_or(0, |r| r.incarnation),
        }
    }

    fn object(self) -> ObjectRef<L> {
        ObjectRef {
            slot: self.slot,
            incarnation: self.incarnation,
        }
    }

    fn attached_to(self) -> Option<ObjectRef<L>> {
        self.host.map(|slot| ObjectRef {
            slot,
            incarnation: self.host_incarnation,
        })
    }
}

/// Hash the two references in their original positions so packing them together leaves
/// the benchmark positions unchanged.
impl<L: Layout> std::hash::Hash for LastKnown<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.object().hash(h);
        self.derived.hash(h);
        self.counters.hash(h);
        self.flags.hash(h);
        self.copiable.hash(h);
        self.attached_to().hash(h);
    }
}

/// What else a [`LastKnown`] row says of the permanent, in one byte: the byte a `bool` of whether
/// it was a token took, which it hashes as.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct KnownFlags(u8);

impl KnownFlags {
    pub const NONE: KnownFlags = KnownFlags(0);
    /// It was a token.
    pub const TOKEN: KnownFlags = KnownFlags(1 << 0);
    /// It was saddled (see CR 702.171b), which the rulings of a saddled Mount's attack
    /// trigger read from a Mount that has left the battlefield.
    pub const SADDLED: KnownFlags = KnownFlags(1 << 1);
    /// It entered the battlefield this turn ([`Tracker::EnteredThisTurn`]), which a damage
    /// modifier asks of a source that has left (see CR 608.2h).
    pub const ENTERED_THIS_TURN: KnownFlags = KnownFlags(1 << 2);

    /// Whether every flag of `other` is set.
    #[inline]
    #[must_use]
    pub const fn contains(self, other: KnownFlags) -> bool {
        self.0 & other.0 == other.0
    }

    /// The flags of both.
    #[inline]
    #[must_use]
    pub const fn union(self, other: KnownFlags) -> KnownFlags {
        KnownFlags(self.0 | other.0)
    }

    /// `flag` if `on`, else none.
    #[inline]
    #[must_use]
    pub const fn when(on: bool, flag: KnownFlags) -> KnownFlags {
        if on { flag } else { KnownFlags::NONE }
    }
}

impl<L: Layout> LastKnown<L> {
    /// The object that left its zone or phased out.
    pub fn object(&self) -> ObjectRef<L> {
        self.references.object()
    }

    /// What it was attached to as it left.
    pub fn attached_to(&self) -> Option<ObjectRef<L>> {
        self.references.attached_to()
    }

    /// Whether it was a token.
    #[inline]
    pub fn is_token(&self) -> bool {
        self.flags.contains(KnownFlags::TOKEN)
    }

    /// Whether it was saddled (see CR 702.171b).
    #[inline]
    pub fn is_saddled(&self) -> bool {
        self.flags.contains(KnownFlags::SADDLED)
    }

    /// Whether it had entered the battlefield in the turn it left.
    #[inline]
    pub fn entered_this_turn(&self) -> bool {
        self.flags.contains(KnownFlags::ENTERED_THIS_TURN)
    }

    /// Whether two rows say the same of the objects they are about, whichever those are:
    /// two triggers of one ability on two such objects are alike in what they read.
    #[inline]
    pub fn alike(&self, other: &LastKnown<L>) -> bool {
        self.derived == other.derived
            && self.counters == other.counters
            && self.flags == other.flags
            && self.copiable == other.copiable
            && self.attached_to() == other.attached_to()
    }
}

/// The rows of [`DepartedSpell`] a [`Small`] game holds: more spells than this leaving the
/// stack at once while abilities that copy them wait stalls the game into [`crate::Large`].
pub const DEPARTED_SPELLS: usize = 2;

/// What a spell was as it last existed on the stack, kept as it left without resolving
/// (countered, bounced, exiled) while an ability that copies it or reads its mana value
/// or types waits or is on the stack. That ability reads this snapshot
/// (see [CR 113.7a]): "Once activated or triggered, an ability exists on the stack
/// independently of its source." see [CR 608.2h]: "If an effect requires information from the
/// game (such as the number of creatures on the battlefield), the answer is determined only
/// once, when the effect is applied. If the effect requires information from a specific
/// object, including the source of the ability itself, the effect uses the current
/// information of that object if it's in the public zone it was expected to be in; if it's
/// no longer in that zone, or if the effect has moved it from a public zone to a hidden zone,
/// the effect uses the object's last known information." The entry holds what a copy takes
/// besides the copiable values (see [CR 707.10]): its card, face, targets, X and casting options
/// paid. Its object is no longer current. An activated ability that was countered while a
/// trigger that copies it waited is kept the same way ([`State::departed_ability`]), with no
/// copiable values, as an ability has none.
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
/// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DepartedSpell<L: Layout = Small> {
    pub entry: StackEntry<L>,
    pub copiable: Copiable<L>,
    /// The spell's card types, including continuous effects, if a cast trigger can read them.
    pub types: vellum_card::Types,
    /// The spell's colors, including continuous effects, if a cast trigger can read them, as
    /// Ancient Cornucopia's "for each of that spell's colors", and the opponent promised its
    /// gift, if one was (see CR 707.10).
    pub colors_and_gift: ColorsAndGift,
    /// The mana spent to cast the spell ([`crate::Memo::ManaSpent`]), if a cast trigger can
    /// read it, as Prompto Argentum's "if at least four mana was spent to cast it".
    pub mana_spent: L::Count,
    /// The modes announced as the spell was cast (see CR 707.10).
    pub modes: vellum_card::ModePicks,
    /// The shares announced as the spell was cast or the ability activated (see CR 707.10).
    pub damage_shares: crate::stack::Shares<L>,
}

impl<L: Layout> std::hash::Hash for DepartedSpell<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.entry.hash(h);
        self.copiable.hash(h);
        self.types.hash(h);
        // Hashed only when kept, so a game with no cast trigger that reads colors hashes as
        // it did before they were kept.
        if self.colors_and_gift != ColorsAndGift::default() {
            self.colors_and_gift.hash(h);
        }
        if self.mana_spent != L::Count::default() {
            self.mana_spent.hash(h);
        }
        self.modes.hash(h);
        if !self.damage_shares.is_empty() {
            self.damage_shares.hash(h);
        }
    }
}

impl Copy for DepartedSpell<Small> {}

/// The colors of a spell and the opponent promised its gift, in one byte so that a row of
/// [`DepartedSpell`] keeps its size: a color in each of bits 0 to 4, and in bits 5 to 7 one more
/// than the opponent's seat, or 0 for none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ColorsAndGift(u8);

const _: () = assert!(Seat::MAX < 1 << (u8::BITS - ColorsAndGift::GIFT));

impl ColorsAndGift {
    const GIFT: u32 = 5;

    fn of(colors: vellum_card::Colors, gift_to: Option<Seat>) -> ColorsAndGift {
        debug_assert!(colors.0 < 1 << Self::GIFT, "five colors");
        ColorsAndGift(colors.0 | gift_to.map_or(0, |seat| (seat as u8 + 1) << Self::GIFT))
    }

    /// The colors.
    pub fn colors(self) -> vellum_card::Colors {
        vellum_card::Colors(self.0 & ((1 << Self::GIFT) - 1))
    }

    /// The opponent promised the gift, if one was.
    pub fn gift_to(self) -> Option<Seat> {
        let seat = usize::from(self.0 >> Self::GIFT).checked_sub(1)?;
        Seat::ALL.get(seat).copied()
    }
}

/// The capabilities under which a departing object's last known information may be needed
/// ([`State::record_departing_sources`]).
const DEPARTING_SOURCES: [Capability; 7] = [
    Capability::ReadsFormerAttachments,
    Capability::ReadsPaid,
    Capability::Lifelink,
    Capability::Deathtouch,
    Capability::DamageKeywords,
    Capability::Hexproof,
    Capability::EnteredThisTurn,
];

impl<L: Layout> State<L> {
    /// The snapshot of `object` kept when it left its zone or phased out.
    #[inline]
    pub fn last_known(&self, object: ObjectRef<L>) -> Option<&LastKnown<L>> {
        self.last_known.iter().find(|row| row.object() == object)
    }

    /// The kept row of what `source` was attached to, if that has left the battlefield (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information." A source still on the battlefield and attached to nothing now remembers the
    /// last host that left it ([`State::remember_host`]), and a source that has left names its
    /// host in its own row. In a game with [`Capability::ReadsDepartedHost`] the host has a row
    /// whenever an ability of `source` that names it was waiting or on the stack as it left.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub fn departed_host(&self, source: ObjectRef<L>) -> Option<&LastKnown<L>> {
        if !self.is_current(source) {
            let host = self.last_known(source)?.attached_to()?;
            return self.last_known(host).filter(|_| !self.is_current(host));
        }
        if self.object(source.slot).attached_to.is_some() {
            return None;
        }
        let link = self.former_host(source.slot)?;
        (self.last_known.iter()).find(|row| link.is(row.object()) && !self.is_current(row.object()))
    }

    /// The rows of last-known information, in the order they were written.
    #[inline]
    pub fn last_known_rows(&self) -> &[LastKnown<L>] {
        self.last_known.as_slice()
    }

    /// Keeps the last-known information of a permanent about to leave the battlefield.
    /// Pass a permanent just checked against this state, with up-to-date layer results.
    /// A second ability looking back at the same permanent uses the same row.
    pub fn record_last_known(&mut self, permanent: Permanent<L>) -> Result<(), Full> {
        debug_assert!(
            !self.flags.derived_dirty,
            "last-known information with stale layers"
        );
        self.save_last_known(permanent.into(), *self.derived(permanent.slot()))
    }

    /// Records what the objects in `slots`, about to move, may still be asked once they have:
    /// the damage abilities and controller of a source ([`State::record_damage_source`])
    /// and an ability source's colors for hexproof from them
    /// ([`State::record_target_source`]) in a game with hexproof, what a card a cost chose
    /// was ([`State::record_paid_card`]), and, in a game that asks, all of a permanent that
    /// entered this turn, which its tracker forgets as it leaves. A game with none of them
    /// pays one test.
    #[inline]
    pub fn record_departing_sources(
        &mut self,
        t: &GameTable,
        slots: impl Iterator<Item = L::Slot>,
    ) -> Result<(), Full> {
        if !t.can_any(DEPARTING_SOURCES) {
            return Ok(());
        }
        self.record_each_departing_source(t, slots)
    }

    #[cold]
    #[inline(never)]
    fn record_each_departing_source(
        &mut self,
        t: &GameTable,
        slots: impl Iterator<Item = L::Slot>,
    ) -> Result<(), Full> {
        for slot in slots {
            if t.can(Capability::ReadsFormerAttachments) {
                self.record_attachments(slot)?;
            }
            if t.can_any([
                Capability::Deathtouch,
                Capability::Lifelink,
                Capability::DamageKeywords,
            ]) {
                self.record_damage_source(t, slot)?;
            }
            if t.can(Capability::ReadsPaid) {
                self.record_paid_card(t, slot)?;
            }
            if t.can(Capability::Hexproof) {
                self.record_target_source(t, slot)?;
            }
            // See CR 608.2h: "If the effect requires information from a specific object,
            // including the source of the ability itself, the effect uses the current
            // information of that object if it's in the public zone it was expected to be
            // in; if it's no longer in that zone, or if the effect has moved it from a public
            // zone to a hidden zone, the effect uses the object's last known information."
            if self.tracked(Tracker::EnteredThisTurn, slot)
                && let Some(permanent) = self.permanent_at(slot)
            {
                self.record_last_known(permanent)?;
            }
        }
        Ok(())
    }

    /// Has each permanent attached to the permanent in `slot`, about to leave, remember it
    /// ([`State::remember_host`]), for the abilities that ask what was attached to it (see
    /// [CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).
    #[cold]
    #[inline(never)]
    fn record_attachments(&mut self, slot: L::Slot) -> Result<(), Full> {
        if self.permanent_at(slot).is_none() {
            return Ok(());
        }
        let host = self.object_ref(slot);
        for i in 0..self.battlefield.len() {
            let other = self.battlefield.as_slice()[i];
            if self.object(other).attached_to() == Some(slot) {
                self.remember_host(other, host)?;
            }
        }
        Ok(())
    }

    /// Saves the keywords and controller before a damage source moves or phases out.
    /// Deathtouch, lifelink, wither and infect use the source's last known information
    /// (see CR 702.2e, see CR 702.15c, see CR 702.80b, see CR 702.90d).
    #[cold]
    #[inline(never)]
    pub fn record_damage_source(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let o = self.object(slot);
        // A card in a shared library or graveyard has no player to receive the life.
        if o.zone() == Zone::Nowhere || o.is_phased_out() || o.owner().is_none() {
            return Ok(());
        }
        let keywords = self.keywords(t, slot);
        if !keywords.intersects(
            Keywords::DEATHTOUCH
                .union(Keywords::LIFELINK)
                .union(Keywords::DAMAGE_AS_COUNTERS),
        ) {
            return Ok(());
        }
        self.record_source(t, slot, keywords)
    }

    /// Remembers a departing source of an ability whose targets may have hexproof from
    /// its colors. The source may be named by a trigger waiting for its targets, as well
    /// as an ability already on the stack (see CR 608.2b).
    #[cold]
    #[inline(never)]
    pub fn record_target_source(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let source = Some(self.object_ref(slot));
        if self
            .stack()
            .iter()
            .any(|entry| entry.source() == source && !entry.targets.is_empty())
            || self
                .triggers()
                .iter()
                .any(|pending| pending.of.source == source)
            || self
                .delayed()
                .iter()
                .any(|delayed| delayed.of.source == source)
        {
            self.record_source(t, slot, self.keywords(t, slot))?;
        }
        Ok(())
    }

    /// Remembers a departing card, in exile say, that a spell's cost chose, for the spell to read
    /// as it resolves (see [CR 608.2h]): "if it's no longer in that zone ... the effect uses the
    /// object's last known information." A permanent's row is written as it leaves the battlefield
    /// (`vellum_rules`' `look_back`).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn record_paid_card(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let card = Some(self.object_ref(slot));
        if self.permanent_at(slot).is_none()
            && self.stack().iter().any(|entry| entry.paid() == card)
        {
            self.record_source(t, slot, self.keywords(t, slot))?;
        }
        Ok(())
    }

    fn record_source(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        keywords: Keywords,
    ) -> Result<(), Full> {
        if let Some(permanent) = self.permanent_at(slot) {
            self.record_last_known(permanent)
        } else {
            let characteristics = self.elsewhere(t, slot);
            self.save_last_known(
                self.object_ref(slot),
                Derived {
                    keywords,
                    power: self.power(t, slot),
                    toughness: self.toughness(t, slot),
                    types: characteristics.types,
                    supertypes: characteristics.supertypes,
                    subtypes: characteristics.subtypes,
                    colors: characteristics.colors,
                    controller: self.controller(slot),
                    ..Derived::default()
                },
            )
        }
    }

    fn save_last_known(&mut self, object: ObjectRef<L>, derived: Derived<L>) -> Result<(), Full> {
        let slot = object.slot;
        if self.last_known(object).is_some() {
            return Ok(());
        }
        let o = self.object(slot);
        // The abilities other objects granted it are bits naming rows of the table of grants,
        // which the layers write again once it has left, so the row keeps none. A granted
        // ability that looks back is matched before the permanent leaves, while the table of
        // grants still holds its row (`vellum_rules`' `look_back_granted`), and resolves from
        // the granting card's grants, so nothing reads it from this row.
        let derived = Derived {
            granted: Default::default(),
            ..derived
        };
        // An Aura put into a graveyard because its creature left is attached to nothing by then,
        // and its row names that creature.
        let host = match o.attached_to {
            Some(host) => Some(self.object_ref(host)),
            None if self.former_host(slot).is_some() => {
                self.departed_host(object).map(LastKnown::object)
            }
            None => None,
        };
        let row = LastKnown {
            references: KnownReferences::new(object, host),
            derived,
            counters: KnownCounters::capture(self.counters(slot))?,
            flags: KnownFlags::when(o.is_token(), KnownFlags::TOKEN).union(self.known_marks(slot)),
            copiable: self.copiable(slot),
        };
        self.last_known.push(row)
    }

    /// The statuses of the permanent in `slot` a row keeps: whether it is saddled, whether it
    /// entered this turn, and who put lore counters on it this turn. With no marked permanent in
    /// the game, the first is one AND ([`State::marks`]), and so is the last for each player.
    #[inline]
    fn known_marks(&self, slot: L::Slot) -> KnownFlags {
        let saddled = self
            .marks(slot)
            .contains(crate::memos::ObjectMarks::SADDLED);
        let entered = self.tracked(Tracker::EnteredThisTurn, slot);
        let known = KnownFlags::when(saddled, KnownFlags::SADDLED)
            .union(KnownFlags::when(entered, KnownFlags::ENTERED_THIS_TURN));
        (self.players().in_seat_order())
            .filter(|&player| self.lore_put_by(slot, player))
            .fold(known, |known, player| {
                known.with_lore_put(player, self.controller(slot))
            })
    }

    /// What `spell`, a spell that left the stack without resolving, was there, if an ability
    /// that reads it was waiting or on the stack as it left ([`DepartedSpell`]).
    #[inline]
    pub fn departed_spell(&self, spell: ObjectRef<L>) -> Option<&DepartedSpell<L>> {
        (self.departed_spells.iter()).find(|row| row.entry.spell() == Some(spell))
    }

    /// The rows of [`DepartedSpell`], in the order they were written.
    #[inline]
    pub fn departed_spells(&self) -> &[DepartedSpell<L>] {
        self.departed_spells.as_slice()
    }

    /// Keeps `entry`, a spell's, just taken off the stack while its card is still in the stack
    /// zone, when a waiting trigger or a stack entry can read its characteristics after it
    /// leaves. Only a game with an ability that reads a departed spell needs a snapshot.
    pub(crate) fn keep_departed_spell(
        &mut self,
        t: &GameTable,
        spell: Spell<L>,
        entry: &StackEntry<L>,
        damage_shares: crate::stack::Shares<L>,
    ) -> Result<(), Full> {
        if !t.can_either(
            Capability::ReadsDepartedSpell,
            Capability::ReadsDepartedTriggeringSpell,
        ) {
            return Ok(());
        }
        let own = t.can(Capability::ReadsDepartedSpell);
        let triggering = t.can(Capability::ReadsDepartedTriggeringSpell);
        let object = Some(spell.into());
        let named =
            self.triggers.iter().any(|tr| {
                (own && tr.of.source == object) || (triggering && tr.info.object == object)
            }) || self.stack.iter().any(|entry| {
                (own && entry.source() == object)
                    || (triggering && entry.info().is_some_and(|info| info.object == object))
            });
        if !named {
            return Ok(());
        }
        let row = DepartedSpell {
            entry: entry.clone(),
            copiable: self.copiable(spell.slot()),
            damage_shares,
            modes: if t.can(Capability::ModalSpells) {
                self.spell_modes(spell.slot())
            } else {
                vellum_card::ModePicks::default()
            },
            types: if triggering {
                self.types(t, spell.slot())
            } else {
                vellum_card::Types::NONE
            },
            colors_and_gift: ColorsAndGift::of(
                if triggering {
                    self.colors(t, spell.slot())
                } else {
                    vellum_card::Colors::NONE
                },
                self.gift_to(spell.slot()),
            ),
            mana_spent: if triggering {
                L::Count::try_from_u64(u64::from(self.mana_spent(spell.slot())))
                    .ok_or(Full::here())?
            } else {
                L::Count::default()
            },
        };
        self.departed_spells.push(row)
    }

    /// Whether a trigger waiting or on the stack names the ability at `place` as the one it
    /// triggered on the activation of, and so may still copy it: such a trigger records the
    /// ability's source too, where a ward trigger, which acts on nothing that has left, does
    /// not.
    pub(crate) fn trigger_acts_on_ability(&self, place: usize) -> bool {
        let names = |info: &TriggerInfo<L>| {
            info.object.is_some() && info.stack_entry() == Some(AbilityTarget::At(place))
        };
        (self.triggers.iter()).any(|tr| names(&tr.info))
            || (self.stack.iter()).any(|entry| entry.info().is_some_and(names))
    }

    /// Keeps `entry`, an ability's just taken off the stack without resolving, for the trigger
    /// that names it ([`State::trigger_acts_on_ability`]).
    #[cold]
    #[inline(never)]
    pub(crate) fn keep_departed_ability(
        &mut self,
        entry: &StackEntry<L>,
        damage_shares: crate::stack::Shares<L>,
    ) -> Result<(), Full> {
        self.departed_spells.push(DepartedSpell {
            entry: entry.clone(),
            modes: self.entry_modes(entry),
            damage_shares,
            ..DepartedSpell::default()
        })
    }

    /// The ability that the trigger `info` names, if it left the stack without resolving while
    /// the trigger waited or was on the stack ([`TriggerInfo::with_stack_entry`]): found by its
    /// source, the last such ability of that source to leave.
    pub fn departed_ability(&self, info: TriggerInfo<L>) -> Option<&DepartedSpell<L>> {
        if info.stack_entry() != Some(AbilityTarget::Gone) {
            return None;
        }
        let source = Some(info.object?);
        (self.departed_spells.iter().rev())
            .find(|row| row.entry.spell().is_none() && row.entry.source() == source)
    }

    /// Repairs the ability targets of the kept spells after the stack entry at `removed` left
    /// from below the top, as for the entries above it: each kept spell's targets named only
    /// places below where it was.
    pub(crate) fn repair_departed_targets(&mut self, removed: usize) {
        for row in self.departed_spells.as_mut_slice() {
            for target in row.entry.targets.as_mut_slice() {
                *target = target.after_removal(removed);
            }
        }
    }

    /// Forgets the rows that no waiting trigger, stack entry or delayed trigger names (a waiting
    /// trigger or stack entry names what its source was attached to, too), and
    /// the kept spells no waiting trigger or stack entry names: the rules call it
    /// as a player would receive priority, when no resolution is under way. The objects
    /// carried by a delayed ability are kept until that same point.
    #[inline]
    pub fn forget_last_known(&mut self) {
        if !self.last_known.is_empty() {
            self.forget_unnamed_rows();
        }
        if !self.departed_spells.is_empty() {
            self.forget_departed_spells();
        }
        if !self.carried_objects.is_empty() {
            self.forget_unnamed_carried_objects();
        }
    }

    #[cold]
    #[inline(never)]
    fn forget_departed_spells(&mut self) {
        let mut kept: L::Queue<DepartedSpell<L>, DEPARTED_SPELLS> = Default::default();
        for row in self.departed_spells.iter() {
            // A spell is named as a trigger's source or object, an ability by its source.
            let spell = row.entry.spell().or(row.entry.source());
            if self
                .triggers
                .iter()
                .any(|tr| tr.of.source == spell || tr.info.object == spell)
                || self.stack.iter().any(|e| {
                    e.source() == spell || e.info().is_some_and(|info| info.object == spell)
                })
            {
                // A subset of a queue of the same capacity.
                kept.push_bounded(row.clone());
            }
        }
        self.departed_spells = kept;
    }

    #[cold]
    #[inline(never)]
    fn forget_unnamed_rows(&mut self) {
        // Without a permanent that remembers a host, or a row that names one, no source's host
        // needs looking for.
        let hosts = self.remembers_hosts()
            || (self.last_known.iter()).any(|row| row.attached_to().is_some());
        let named = |r: ObjectRef<L>| {
            let names = |source, object| source == Some(r) || object == Some(r);
            let was_host = |source: Option<ObjectRef<L>>| {
                source
                    .filter(|_| hosts)
                    .and_then(|source| self.departed_host(source))
                    .is_some_and(|host| host.object() == r)
            };
            self.triggers
                .iter()
                .any(|tr| names(tr.of.source, tr.info.object) || was_host(tr.of.source))
                || self
                    .delayed
                    .iter()
                    .any(|tr| names(tr.of.source, tr.info.object))
                || self.stack.iter().any(|entry| {
                    entry.source() == Some(r)
                        || was_host(entry.source())
                        || entry.info().is_some_and(|i| i.object == Some(r))
                        || entry.paid() == Some(r)
                        || entry
                            .targets
                            .iter()
                            .any(|target| target.as_object() == Some(r))
                })
        };
        let mut kept: L::Queue<LastKnown<L>, LAST_KNOWN> = Default::default();
        for row in self.last_known.iter().filter(|row| named(row.object())) {
            // A subset of a queue of the same capacity.
            kept.push_bounded(row.clone());
        }
        self.last_known = kept;
    }

    /// A phased-in object uses its current characteristics. If it phases out again, a new
    /// snapshot must reflect what it was at the second phase-out.
    pub(crate) fn forget_phased_in_sources(&mut self, slots: Bitboard<L::Slot>) {
        if self.last_known.is_empty() {
            return;
        }
        let mut kept: L::Queue<LastKnown<L>, LAST_KNOWN> = Default::default();
        for row in self.last_known.iter() {
            if !(slots.contains(row.object().slot) && self.is_current(row.object())) {
                // A subset of a queue of the same capacity.
                kept.push_bounded(row.clone());
            }
        }
        self.last_known = kept;
    }

    /// Each row describes a different object that left its zone or is phased out.
    pub(crate) fn check_last_known(&self) -> Result<(), Violation> {
        let rows = self.last_known.as_slice();
        for (i, row) in rows.iter().enumerate() {
            check(
                !self.is_current(row.object()) || self.object(row.object().slot).is_phased_out(),
                "last-known information of a current object that is phased in",
                None,
            )?;
            check(
                rows[..i].iter().all(|other| other.object() != row.object()),
                "two rows of last-known information of one object",
                None,
            )?;
        }
        let spells = self.departed_spells.as_slice();
        for (i, row) in spells.iter().enumerate() {
            let spell = row.entry.spell();
            check(
                spell.is_some() || row.entry.source().is_some(),
                "a kept ability has no source",
                None,
            )?;
            check(
                spell.is_none() || spells[..i].iter().all(|other| other.entry.spell() != spell),
                "two kept entries of one spell",
                None,
            )?;
        }
        Ok(())
    }
}
