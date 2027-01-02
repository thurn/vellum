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

mod announced;
mod attackers;
mod cast;
mod changed_names;
mod choice;
mod departed_spell;
mod departing;
mod epic;
mod exiled_spell;
mod flags;
mod gift;
mod helped;
mod names;
mod standing;

pub use announced::Announced;
pub use attackers::asks_of_attackers;
pub use changed_names::ChangedNames;
pub use departed_spell::{DEPARTED_SPELLS, DepartedSpell};
pub use exiled_spell::RememberedSpell;
pub use flags::KnownFlags;
pub use gift::ColorsAndGift;
pub use helped::Helped;
pub use names::OtherNames;
pub(crate) use names::relayout as relayout_names;
pub use standing::Standing;

use vellum_card::{FaceIx, Keywords};

use crate::bitboard::Bitboard;
use crate::counters::KnownCounts;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::invariants::{Violation, check};
use crate::layout::{Layout, Number, Queue, Small, UnsignedNumber as _};
use crate::memos::Inherited;
use crate::object::{Derived, ObjectRef};
use crate::player_set::{DamagedAndBearer, PlayerSet};
use crate::query::Copiable;
use crate::reference::Permanent;
use crate::state::State;
use crate::table::GameTable;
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
    /// Base power as it last existed on the battlefield (see CR 208.4b, see CR 608.2h).
    pub base_power: L::Pt,
    /// Its mana value ([`State::mana_value`]) in the zone it left (see CR 608.2h). A spell counts
    /// the X announced for it, and of a split card only the half that was cast (see CR 202.3e, see
    /// CR 709.4b), which its card no longer says once it has left the stack.
    pub mana_value: L::Count,
    pub counters: KnownCounts<L>,
    /// Whether it was a token, was saddled, was cast, and the rest of [`KnownFlags`].
    pub flags: KnownFlags,
    /// How many creatures had crewed it that turn ([`State::crewers`]), and how many times it had
    /// mutated ([`State::times_mutated`]).
    pub helped: Helped<L>,
    /// The kinds of creature that had crewed it that turn ([`State::crewer_kinds`]).
    pub crewer_kinds: L::Count,
    /// How much damage it had been dealt that turn ([`State::damage_taken`]), in a game with a
    /// card that asks.
    pub damage_taken: L::Count,
    /// Whether it was attacking, had attacked that combat, was modified and was suspected as it
    /// left, and the zone it was cast from, read with [`LastKnown::was_attacking`],
    /// [`LastKnown::attacked_this_combat`], [`LastKnown::was_modified`],
    /// [`LastKnown::was_suspected`] and [`LastKnown::was_cast_from`].
    pub standing: Standing,
    /// Players damaged this game and in combat this turn, and whether it was its
    /// controller's Ring-bearer (see CR 701.54e). Protection from Ring-bearers
    /// checks that designation even after the source leaves (see CR 608.2h).
    pub(crate) damaged_and_bearer: DamagedAndBearer<L>,
    /// The players it had attacked that turn ([`State::players_attacked`]), in a game with a card
    /// that asks.
    pub(crate) combat_history: crate::player_set::CombatHistory,
    /// The modes chosen for its ability that says "choose one that hasn't been chosen" and waited
    /// as it left, a bit each by the mode's printed place ([`State::keep_modes_chosen`]). The
    /// waiting triggers of that ability choose among the others and add theirs
    /// ([`State::modes_chosen_before`]).
    pub modes_chosen: u8,
    /// Which of the game's counted cast filters accepted the spell it was as it became cast
    /// ([`crate::memos::Memo::Cast`]), read with [`LastKnown::cast_matched`].
    pub(crate) cast_filters: u8,
    /// The values it had chosen as it entered ([`State::all_chosen`]), read with
    /// [`State::chosen_by`].
    pub(crate) chosen: choice::KnownChoices<L>,
    /// The other card names chosen for it, by number ([`crate::chosen::ChosenValue::number`]):
    /// each beyond the first, and each that an ability of it chose once it had left
    /// ([`State::names_chosen_by`]).
    pub(crate) other_names: L::OtherNames,
    /// The costs paid for the spell it was ([`crate::memos::Memo::Paid`]).
    pub(crate) paid: vellum_card::CastingKinds,
    /// What it remembered that a copy of it may take ([`State::inherited`]): the X of an X/X
    /// token and the permanent that created it. Both memos end as it leaves.
    pub inherited: Inherited<L>,
    /// The names that stickers and effects had given it, read with [`LastKnown::names`].
    pub(crate) changed_names: L::ChangedNames,

    pub copiable: Copiable<L>,
}

impl Copy for LastKnown<Small> {}

impl<L: Layout> LastKnown<L> {
    /// The players this permanent attacked in the turn it left.
    pub fn players_attacked(&self) -> PlayerSet {
        self.combat_history.players()
    }

    /// Whether it had been declared as an attacker in the turn it left, in a game with a card that
    /// asks.
    pub fn attacked_this_turn(&self) -> bool {
        self.combat_history.attacked()
    }

    /// Whether it attacked or blocked in the combat in which it left.
    pub fn declared_this_combat(&self) -> bool {
        self.combat_history.declared()
    }
}

impl<L: Layout> State<L> {
    /// Keeps a departing source's declaration for the second check of an intervening
    /// condition (see CR 603.4 and see CR 608.2h).
    pub fn keep_declaration(&mut self, object: ObjectRef<L>) {
        if let Some(row) = self
            .last_known
            .as_mut_slice()
            .iter_mut()
            .find(|row| row.object() == object)
        {
            row.combat_history.declare();
        }
    }
}

/// Keeping both slots together saves the two padding bytes between slots and incarnations
/// in two separate `ObjectRef` values in `Small`. The counter snapshot uses those bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct KnownReferences<L: Layout> {
    slot: L::Slot,
    host: Option<L::Slot>,
    incarnation: u16,
    // Without a host slot, this holds the enchanted seat plus one, or zero for no attachment.
    host_incarnation: u16,
}

impl<L: Layout> KnownReferences<L> {
    pub(crate) fn new(
        object: ObjectRef<L>,
        attached_to: Option<ObjectRef<L>>,
        player: Option<Seat>,
    ) -> Self {
        debug_assert!(attached_to.is_none() || player.is_none());
        Self {
            slot: object.slot,
            host: attached_to.map(|r| r.slot),
            incarnation: object.incarnation,
            host_incarnation: match attached_to {
                Some(host) => host.incarnation,
                None => player.map_or(0, |seat| u16::from(seat.get()) + 1),
            },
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
        // The two are equal in every game with no card that reads a base power, so a row there
        // hashes as it did before this was kept.
        let power = self.derived.power;
        if self.base_power != power {
            self.base_power.hash(h);
        }
        // The copiable values below say the mana value of a permanent with its front face up, so
        // only another row hashes it. A back face may be a copy's, whose mana value is 0 (see CR
        // 712.6d), and a spell's depends on its X.
        if !self.was_permanent() || self.copiable.face_up() != FaceIx::FRONT {
            self.mana_value.hash(h);
        }
        self.counters.hash(h);
        let [flags, more_flags] = self.flags.bytes();
        flags.hash(h);
        // Each is hashed only when it says something, so a row that says neither hashes as it did
        // before either was kept.
        // A row that says only that it was attacking writes the byte a `bool` of that wrote.
        if self.standing != Standing::default() {
            self.standing.hash(h);
        }
        let damaged = self.damaged_and_bearer.combat();
        if !damaged.is_empty() {
            damaged.hash(h);
        }
        if self.combat_history != crate::player_set::CombatHistory::default() {
            self.combat_history.hash(h);
        }
        if self.modes_chosen != 0 {
            self.modes_chosen.hash(h);
        }
        // Hashed only when it chose one, so any other row hashes as it did before.
        if !self.chosen.is_none() {
            self.chosen.hash(h);
        }
        // Tagged with a kind that `chosen` never starts with.
        if self.changed_names != L::ChangedNames::default() {
            self.changed_names.hash(h);
        }
        if !self.other_names.numbers().is_empty() {
            u8::MAX.hash(h);
            self.other_names.numbers().hash(h);
        }
        // The same of the costs that were paid for it.
        if self.paid != vellum_card::CastingKinds::NONE {
            self.paid.hash(h);
        }
        self.copiable.hash(h);
        // Hashed only when it remembered either, so any other row hashes as it did before.
        if self.inherited != Inherited::NOTHING {
            self.inherited.hash(h);
        }
        self.attached_to().hash(h);
        if let Some(player) = self.enchanted_player() {
            player.hash(h);
        }
        // Hashed only when a creature crewed it, so any other row hashes as it did before.
        if self.helped.crewers() != 0 {
            self.helped.crewers().hash(h);
        }
        // Hashed only when a card asked and the answer was yes, for the same reason.
        if !self.crewer_kinds.is_zero() {
            self.crewer_kinds.hash(h);
        }
        if !self.damage_taken.is_zero() {
            self.damage_taken.hash(h);
        }
        // Tagged, so that it is not taken for the damage above.
        if self.helped.times_mutated() != 0 {
            1u8.hash(h);
            self.helped.times_mutated().hash(h);
        }
        if self.was_ring_bearer() {
            2u8.hash(h);
        }
        let game = self.damaged_and_bearer.game();
        if !game.is_empty() {
            3u8.hash(h);
            game.hash(h);
        }
        if more_flags != 0 {
            4u8.hash(h);
            more_flags.hash(h);
        }
        if self.cast_filters != 0 {
            5u8.hash(h);
            self.cast_filters.hash(h);
        }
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

    /// The player this Aura enchanted as it left (see CR 608.2h).
    pub fn enchanted_player(&self) -> Option<Seat> {
        if self.references.host.is_some() {
            return None;
        }
        let index = self.references.host_incarnation.checked_sub(1)?;
        Seat::ALL.get(usize::from(index)).copied()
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

    /// Whether it was monstrous (see CR 701.37b).
    #[inline]
    pub fn is_monstrous(&self) -> bool {
        self.flags.contains(KnownFlags::MONSTROUS)
    }

    /// Whether it was renowned as it left (see CR 702.112b).
    #[inline]
    pub fn was_renowned(&self) -> bool {
        self.flags.contains(KnownFlags::RENOWNED)
    }

    /// Whether it had entered the battlefield in the turn it left.
    #[inline]
    pub fn entered_this_turn(&self) -> bool {
        self.flags.contains(KnownFlags::ENTERED_THIS_TURN)
    }

    /// Whether it had come under its controller's control in the turn it left, in a game with a
    /// card that asks.
    #[inline]
    pub fn came_under_control_this_turn(&self) -> bool {
        self.flags
            .contains(KnownFlags::CAME_UNDER_CONTROL_THIS_TURN)
    }

    /// Whether it was its controller's Ring-bearer as it left.
    #[inline]
    pub fn was_ring_bearer(&self) -> bool {
        self.damaged_and_bearer.ring_bearer()
    }

    /// Whether it was a blocking creature as it left (see CR 509.1g and see CR 608.2h). Kept in a
    /// game with a card that asks ([`crate::table::Capability::ReadsBlockingAtDeath`]).
    #[inline]
    pub fn was_blocking(&self) -> bool {
        self.damaged_and_bearer.blocking()
    }

    /// Whether two rows say the same of the objects they are about, whichever those are:
    /// two triggers of one ability on two such objects are alike in what they read.
    #[inline]
    pub fn alike(&self, other: &LastKnown<L>) -> bool {
        self.derived == other.derived
            && self.base_power == other.base_power
            && self.mana_value == other.mana_value
            && self.counters == other.counters
            && self.flags == other.flags
            && self.helped == other.helped
            && self.crewer_kinds == other.crewer_kinds
            && self.damage_taken == other.damage_taken
            && self.standing == other.standing
            && self.damaged_and_bearer == other.damaged_and_bearer
            && self.combat_history == other.combat_history
            && self.modes_chosen == other.modes_chosen
            && self.cast_filters == other.cast_filters
            && self.chosen == other.chosen
            && self.other_names == other.other_names
            && self.copiable == other.copiable
            && self.inherited == other.inherited
            && self.attached_to() == other.attached_to()
            && self.enchanted_player() == other.enchanted_player()
    }
}

impl<L: Layout> State<L> {
    /// The snapshot of `object` kept when it left its zone or phased out.
    #[inline]
    pub fn last_known(&self, object: ObjectRef<L>) -> Option<&LastKnown<L>> {
        self.last_known.iter().find(|row| row.object() == object)
    }

    /// The row of the permanent that became `card` as it was put into a graveyard. A "put into a
    /// graveyard from the battlefield" trigger carries the card (see [CR 400.7e]), and asks about
    /// the permanent as it last was (see [CR 603.10a]): "Some zone-change triggers look back in
    /// time. These are leaves-the-battlefield abilities".
    ///
    /// [CR 400.7e]: https://yawgatog.com/resources/magic-rules/#R4007e
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    #[cold]
    #[inline(never)]
    pub fn last_known_before(&self, card: ObjectRef<L>) -> Option<&LastKnown<L>> {
        self.last_known(ObjectRef {
            incarnation: card.incarnation.wrapping_sub(1),
            ..card
        })
    }

    /// The kept row of what `source` was attached to, if that has left the battlefield (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information." A source still on the battlefield and attached to nothing now remembers the
    /// last host that left it ([`State::remember_host`]), and a source that has left names its
    /// host in its own row. In a game with [`Capability::ReadsDepartedHost`] the host has a row
    /// whenever an ability of `source` that names it was waiting or on the stack as it left.
    ///
    /// A host that phased out took `source` with it (see CR 702.26g), and both are still attached,
    /// so the host is found through the attachment.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    pub fn departed_host(&self, source: ObjectRef<L>) -> Option<&LastKnown<L>> {
        if !self.is_current(source) {
            let host = self.last_known(source)?.attached_to()?;
            return self.last_known(host).filter(|_| !self.is_current(host));
        }
        if let Some(host) = self.object(source.slot).attached_to {
            return (self.last_known(self.object_ref(host)))
                .filter(|_| self.phased_out.contains(host));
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
    pub fn record_last_known(
        &mut self,
        t: &GameTable,
        permanent: Permanent<L>,
    ) -> Result<(), Full> {
        debug_assert!(
            !self.flags.derived_dirty,
            "last-known information with stale layers"
        );
        self.save_last_known(t, permanent.into(), *self.derived(permanent.slot()))
    }

    /// Keeps a row of the object in `slot`, on the battlefield or in another zone: what a
    /// source, or a card an ability's targets are compared with, was before it left.
    pub fn record_source(
        &mut self,
        t: &GameTable,
        slot: L::Slot,
        keywords: Keywords,
    ) -> Result<(), Full> {
        if let Some(permanent) = self.permanent_at(slot) {
            self.record_last_known(t, permanent)
        } else {
            let characteristics = self.elsewhere(t, slot);
            self.save_last_known(
                t,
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

    fn save_last_known(
        &mut self,
        t: &GameTable,
        object: ObjectRef<L>,
        derived: Derived<L>,
    ) -> Result<(), Full> {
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
        let player = o.enchanted_player();
        let host = match o.attached_to {
            Some(host) => Some(self.object_ref(host)),
            None if player.is_none() && self.former_host(slot).is_some() => {
                self.departed_host(object).map(LastKnown::object)
            }
            None => None,
        };
        let base_power = self.last_known_base_power(slot, derived.power);
        let mana_value = L::Count::try_from_u64(self.mana_value(t, slot)).ok_or(Full::here())?;
        let row = LastKnown {
            references: KnownReferences::new(object, host, player),
            derived,
            base_power,
            mana_value,
            counters: KnownCounts::capture(self.counters(slot))?,
            flags: KnownFlags::when(o.is_token_permanent(), KnownFlags::TOKEN)
                .union(self.known_marks(slot)),
            helped: Helped::new(self.crewers(slot), self.times_mutated(slot).to_u64())?,
            crewer_kinds: self.crewer_kinds(slot),
            damage_taken: self.damage_taken(slot),
            standing: self.standing(slot),
            damaged_and_bearer: DamagedAndBearer::new(
                self.combat_damaged(slot),
                self.players_damaged_this_game(slot),
                self.ring_bearer(self.controller(slot)) == Some(slot),
                false,
            ),
            combat_history: self.combat_history(slot),
            modes_chosen: 0,
            cast_filters: self.cast_filters(slot).unwrap_or(0),
            chosen: choice::KnownChoices::of(self.all_chosen(slot)),
            other_names: self.other_names(slot)?,
            paid: self.costs_paid(slot),
            inherited: self.inherited(t, slot),
            changed_names: self.names_to_keep(t, slot)?,

            copiable: self.copiable(slot),
        };
        self.last_known.push(row)?;
        if self.has_sheets() {
            self.keep_known_stickers(object)?;
        }
        Ok(())
    }

    /// The statuses of the permanent in `slot` a row keeps: whether it is saddled, whether it
    /// was cast, whether it entered or came under its controller's control this turn, and who put
    /// lore counters on it this turn. With no marked permanent in the game, the first is one AND
    /// ([`State::marks`]), and so is the last for each player.
    #[inline]
    fn known_marks(&self, slot: L::Slot) -> KnownFlags {
        let marks = self.marks(slot);
        let saddled = marks.contains(crate::memos::ObjectMarks::SADDLED);
        let renowned = marks.contains(crate::memos::ObjectMarks::RENOWNED);
        let entered = self.tracked(Tracker::EnteredThisTurn, slot);
        let came = self.came_under_control_this_turn(slot);
        let monstrous = self.is_monstrous(slot);
        let known = KnownFlags::when(saddled, KnownFlags::SADDLED)
            .union(KnownFlags::when(renowned, KnownFlags::RENOWNED))
            .union(KnownFlags::when(entered, KnownFlags::ENTERED_THIS_TURN))
            .union(KnownFlags::when(
                came,
                KnownFlags::CAME_UNDER_CONTROL_THIS_TURN,
            ))
            .union(KnownFlags::when(monstrous, KnownFlags::MONSTROUS))
            .union(KnownFlags::when(self.was_cast(slot), KnownFlags::CAST))
            .union(KnownFlags::when(
                !self.was_cast(slot) && self.was_cast_by_anyone(slot),
                KnownFlags::CAST_BY_ANOTHER,
            ));
        (self.players().in_seat_order())
            .filter(|&player| self.lore_put_by(slot, player))
            .fold(known, |known, player| {
                known.with_lore_put(player, self.controller(slot))
            })
    }

    /// Forgets the rows that no waiting trigger, stack entry or delayed trigger names (a waiting
    /// trigger or stack entry names what its source was attached to, too, and the entrants it
    /// carries), that no cost of a kept spell or ability took, since a copy of it reads that too,
    /// and that no lasting replacement is about ([`State::replacing_about`]), and
    /// the kept spells no waiting trigger or stack entry names, no epic ability copies and no card in
    /// exile was: the rules
    /// call it as a player would receive priority, when no resolution is under way. The objects
    /// carried by a delayed ability are kept until that same point.
    #[inline]
    pub fn forget_last_known(&mut self) {
        // The groups go first, because a carried object's row lasts as long as its group.
        if !self.carried_objects.is_empty() {
            self.forget_unnamed_carried_objects();
        }
        if !self.last_known.is_empty() {
            self.forget_unnamed_rows();
        }
        if !self.departed_spells.is_empty() {
            self.forget_departed_spells();
        }
        self.forget_followed();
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
            // A trigger that carries the card a permanent became reads the permanent's row
            // ([`State::last_known_before`]).
            let card = Some(ObjectRef {
                incarnation: r.incarnation.wrapping_add(1),
                ..r
            });
            let was_host = |source: Option<ObjectRef<L>>| {
                source
                    .filter(|_| hosts)
                    .and_then(|source| self.departed_host(source))
                    .is_some_and(|host| host.object() == r)
            };
            self.triggers
                .iter()
                .any(|tr| {
                    names(tr.of.source, tr.info.object)
                        || tr.info.object == card
                        || was_host(tr.of.source)
                })
                || self
                    .delayed
                    .iter()
                    .any(|tr| names(tr.of.source, tr.info.object))
                || self.stack.iter().any(|entry| {
                    entry.source() == Some(r)
                        || was_host(entry.source())
                        || entry
                            .info()
                            .is_some_and(|i| i.object == Some(r) || i.object == card)
                        || entry.paid() == Some(r)
                        || entry
                            .targets
                            .iter()
                            .any(|target| target.as_object() == Some(r))
                })
                // A countered ability that a trigger may still copy: the copy uses "the objects
                // used to pay the costs of the original" (see CR 707.10).
                || (self.departed_spells.iter()).any(|row| row.entry.paid() == Some(r))
                || self.carries_entrant(r)
                || self.replacing_about(r)
                || self.shield_names_source(r)
                // It deals the damage that a later draw is replaced with (see CR 608.2h).
                || self.next_draw_by(r)
                // So does what happens instead of a later loss.
                || self.next_loss_by(r)
                || self.is_departed_convoker(r)
        };
        let mut kept: L::Queue<LastKnown<L>, LAST_KNOWN> = Default::default();
        for row in self.last_known.iter().filter(|row| named(row.object())) {
            // A subset of a queue of the same capacity.
            kept.push_bounded(row.clone());
        }
        self.last_known = kept;
        if self.has_sheets() {
            self.forget_known_stickers();
        }
    }

    /// Drops the rows of those of `slots` whose object is still the one the row is of: a
    /// phased-in object, or a permanent that an effect meant to move and did not. Its current
    /// characteristics are read, and if it leaves or phases out later, a new row must reflect
    /// what it is then.
    pub fn forget_current_sources(&mut self, slots: Bitboard<L::Slot>) {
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
        if self.has_sheets() {
            self.forget_known_stickers();
        }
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

/// Whether `filter` asks only about counters, which a row keeps: a condition of an ability about
/// what it triggered on needs the row kept, to be asked once that has left (see CR 608.2h). The
/// row does not answer it as it answers [`reads_characteristics`].
pub fn reads_counter_filter(filter: &vellum_card::Filter) -> bool {
    use vellum_card::Filter;
    if let Filter::Not(inner) = filter {
        return reads_counter_filter(inner);
    }
    matches!(filter, Filter::WithCounter(_) | Filter::CountersAtLeast(..))
}

/// A condition about what the snapshot keeps, its characteristics or whether it attacked this
/// turn, including a combination of those tests. Other filters may require a live object (see CR 608.2h).
pub fn reads_characteristics(filter: &vellum_card::Filter) -> bool {
    use vellum_card::Filter;
    if let Filter::Not(inner) = filter {
        return reads_characteristics(inner);
    }
    if let Filter::All(parts) | Filter::AnyOf(parts) = filter {
        return parts.iter().all(reads_characteristics);
    }
    if let Filter::Whose(players) = filter {
        return !matches!(players, vellum_card::Players::Chosen);
    }
    matches!(
        filter,
        Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::SubtypeWord(_)
            | Filter::Historic
            | Filter::Keywords(_)
            | Filter::ColorWords(_)
            | Filter::Colored
            | Filter::ColorNotedInDraft(_)
            | Filter::CreatureTypeNotedInDraft(_)
            | Filter::CreatureTypeCountAtLeast(_)
            | Filter::Colorless
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::Token
            | Filter::AttackedThisTurn
            | Filter::Modified
    )
}
