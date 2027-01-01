//! The abilities an object has now: the one query every rules decision that reads an
//! object's abilities asks ([`State::abilities`]).
//!
//! Implements: CR 612.3
//!
//! An object's abilities come from three places. Its face up has its own, which a permanent
//! may have lost to an ability-removing effect, a merged permanent has those of the cards
//! under its top card (see [CR 702.140e]), and another object's effect may grant it more
//! (see [CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters, ability-removing effects,
//! and effects that say an object can't have an ability are applied." A reader that walked the
//! face itself would miss the granted ones and must remember the lost ones, so no reader does:
//! each asks this query and gets them all, in one fixed order.
//!
//! [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
//! [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f

use vellum_card::{Ability, AbilityIx, FaceIx, ObjectAbility};

use crate::copiable::defines_pt;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::object::{AbilityMask, Flag, GrantRef, GrantRow, GrantSource};
use crate::query::Copiable;
use crate::state::State;
use crate::table::{Capability, GameTable};

mod lent;
mod settled_loan;
mod this_ability;
mod uses;

pub use lent::LentIdentity;
pub(crate) use lent::lent_spec;
pub use settled_loan::PrintedAbility;
pub use this_ability::ThisAbility;

impl<L: Layout> State<L> {
    /// Every ability the object in `slot` has now, in a fixed order: the abilities of its
    /// face up that it has not lost, by their index on the face, then, of a split card off the
    /// stack, those of its other half numbered after them (see [CR 709.4c]: "A split card has
    /// each card type specified on either of its halves and each ability in the text box of
    /// each half"), then, of a merged permanent,
    /// those of the cards under its top card from the top of the pile down
    /// ([`Copiable::merged_faces`]), then those other objects granted it, in the order the
    /// layers granted them ([`crate::object::Derived::granted`]): the `k`th of them is
    /// [`ObjectAbility::Granted`]`(k)`. Its
    /// face up is that of its copiable values ([`State::copiable`]), so a face-down
    /// permanent has none of its hidden card's. An object in a zone other than the
    /// battlefield has no layer results, so it has every ability of its face and none
    /// granted by them; what a resolved effect gave a card is [`State::card_grant`]'s.
    ///
    /// It costs what walking the face costs: with no permanent missing an ability, as most
    /// games go, the face's abilities come with no test each, after one test of a flag the
    /// layers store, and in a game with no card that grants an ability
    /// ([`Capability::Grants`]) the granted part is skipped after one AND, as are the other
    /// half and the merged part in a game with no split card and no card that merges
    /// ([`Capability::OtherFaceAbilities`]).
    ///
    /// # Panics
    ///
    /// In debug builds, for a permanent that lost or was granted an ability while the layer
    /// results are stale.
    ///
    /// [CR 709.4c]: https://yawgatog.com/resources/magic-rules/#R7094c
    #[expect(
        clippy::inline_always,
        reason = "the graveyard check left the whole iterator construction out of line in mana scans"
    )]
    #[inline(always)]
    pub fn abilities<'s>(&'s self, t: &'s GameTable, slot: L::Slot) -> Abilities<'s, L> {
        if self.lost_abilities_in_graveyard(t, slot) {
            return self.ability_iter(t, slot, &[], DONE, false);
        }
        let face = self.definition(slot).face(t).abilities;
        // The out-of-line part looks up a split card's other half off the stack (see CR 709.4c)
        // or the other faces of a merged permanent.
        let place = if t.can(Capability::OtherFaceAbilities) {
            0
        } else {
            OWN_ONLY
        };
        self.ability_iter(t, slot, face, place, self.flags.abilities_lost)
    }

    /// The abilities the permanent in `slot` has now without those lent to it, which whoever
    /// lends them on walks row by row ([`vellum_card::LentFrom::Battlefield`]).
    fn unlent_abilities<'s>(&'s self, t: &'s GameTable, slot: L::Slot) -> Abilities<'s, L> {
        let mut all = self.abilities(t, slot);
        for (k, row) in self.grant_rows().iter().enumerate() {
            if row.is_lent() {
                all.granted = all.granted.without_row(k);
            }
        }
        all
    }

    /// The abilities granted or lent to the permanent in `slot`, in the same order as
    /// [`State::abilities`]. Callers that already read the face can start at the grant rows.
    #[inline]
    pub fn granted_abilities<'s>(&'s self, t: &'s GameTable, slot: L::Slot) -> Abilities<'s, L> {
        self.ability_iter(t, slot, &[], DONE, false)
    }

    #[inline]
    fn ability_iter<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
        own: &'static [Ability],
        place: u8,
        check_lost: bool,
    ) -> Abilities<'s, L> {
        // In a game where nothing grants an ability, the granted part is empty, and the mask
        // is not read.
        let granted = if t.can(Capability::Grants) {
            self.granted_to(slot)
        } else {
            L::AbilityMask::default()
        };
        Abilities {
            state: self,
            slot,
            own: own.iter(),
            place,
            index: 0,
            check_lost,
            granted,
            next_grant: 0,
            next_lent: 0,
            table: t,
        }
    }

    /// Whether any permanent in the game has lost an ability in layer 6.
    #[inline]
    pub fn any_abilities_lost(&self) -> bool {
        self.flags.abilities_lost
    }

    /// Whether the object in `slot` has `ability` now ([`State::abilities`]): one of its own
    /// it has not lost ([`State::has_ability`]), a `k`th granted one, one of a merged face, or
    /// one from a lent row of the table of grants.
    #[inline]
    pub fn has(&self, t: &GameTable, slot: L::Slot, ability: ObjectAbility) -> bool {
        match ability {
            ObjectAbility::Own(index) => {
                !self.lost_abilities_in_graveyard(t, slot) && self.has_ability(slot, index)
            }
            ObjectAbility::Granted(k) => self.granted_row(slot, k).is_some(),
            ObjectAbility::Merged(place, _) => self.has_merged(t, slot, place, ability),
            ObjectAbility::Lent(row, _) => {
                self.has_lent_row(slot, row)
                    && (!self.grants.any_loss || self.lent_ability(t, slot, ability).is_some())
            }
            ObjectAbility::CardGrant(k) => self.card_grant(t, slot, k).is_some(),
        }
    }

    /// Whether the object in `slot` has a lent row at `row` of the table of grants
    /// ([`State::has`]). Out of line: a game with no lending card never asks.
    #[cold]
    #[inline(never)]
    fn has_lent_row(&self, slot: L::Slot, row: u8) -> bool {
        let row_ix = usize::from(row);
        self.granted_to(slot).has_row(row_ix)
            && self.grant_rows().get(row_ix).is_some_and(|r| r.is_lent())
    }

    /// The card, face, ability index and ability that `ability`, an ability lent to the
    /// permanent in `slot` ([`ObjectAbility::Lent`]), names, if the permanent has it now.
    #[inline(never)]
    pub fn lent_ability(
        &self,
        t: &GameTable,
        slot: L::Slot,
        ability: ObjectAbility,
    ) -> Option<LentIdentity<L>> {
        let ObjectAbility::Lent(row, k) = ability else {
            return None;
        };
        let row_ix = usize::from(row);
        if !self.has_lent_row(slot, row) {
            return None;
        }
        let lent = self.lent_in_row(t, row_ix, k)?;
        let (card, face, index, _) = lent;
        (!self.lost_loan(slot, row_ix, (card, face, index), usize::MAX)).then_some(lent)
    }

    /// Whether the object in `slot` is a merged permanent with a card at `place` under it whose
    /// abilities it has ([`State::has`]). Out of line: a game with no card that merges never
    /// asks.
    #[cold]
    #[inline(never)]
    fn has_merged(&self, t: &GameTable, slot: L::Slot, place: u8, ability: ObjectAbility) -> bool {
        (self.merged_values(t, slot)).is_some_and(|values| values.merged_face(place).is_some())
            && (!(self.lost_beyond_mana(slot) || self.grants.any_loss)
                || self.merged_ability(t, slot, ability).is_some())
    }

    /// The values of the merged permanent in `slot` whose merged faces it has the abilities
    /// of ([`Copiable::merged_faces`]): none for an object that is not one, after a test of
    /// the game's capability in a game with no card that merges. Only a copy effect makes
    /// a merged permanent's values ([`State::merge`]), so an object with no copy effect is
    /// not one. A permanent that took the rules text of another in an exchange has its abilities
    /// the same way ([`State::exchanged_text`]).
    #[inline]
    fn merged_values(&self, t: &GameTable, slot: L::Slot) -> Option<Copiable<L>> {
        if !t.can(Capability::Merges) {
            return None;
        }
        let o = self.object(slot);
        if !o.on_battlefield() || !self.keeps_merged(slot) {
            return None;
        }
        self.exchanged_text(slot)
            .or_else(|| o.flags().has(Flag::Copy).then(|| self.copiable(slot)))
    }

    /// The card, face and ability that `ability`, an ability of a card under the merged
    /// permanent in `slot` ([`ObjectAbility::Merged`]), names, if the permanent has it now.
    pub fn merged_ability(
        &self,
        t: &GameTable,
        slot: L::Slot,
        ability: ObjectAbility,
    ) -> Option<(L::Card, FaceIx, AbilityIx, &'static Ability)> {
        let ObjectAbility::Merged(place, index) = ability else {
            return None;
        };
        let (card, face, omits_pt) = self
            .merged_values(t, slot)?
            .merged_faces_with_pt_omission(t)
            .nth(usize::from(place))?;
        let a = t.def(card).face(face).abilities.get(index.index())?;
        if (omits_pt && defines_pt(a))
            || !self.keeps_merged_ability(t, slot, a)
            || self.lost_merged(slot, (card, face, index))
        {
            return None;
        }
        Some((card, face, index, a))
    }

    /// Whether the permanent in `slot` has lost every ability but mana abilities, or every one,
    /// those among them that are on no face ([`AbilityMask::beyond_mana`]).
    #[cold]
    #[inline(never)]
    pub fn lost_beyond_mana(&self, slot: L::Slot) -> bool {
        self.flags.abilities_lost
            && (self.battlefield_position(slot)).is_some_and(|i| {
                debug_assert!(!self.flags.derived_dirty, "derived read while dirty");
                { self.derived[i].lost }.beyond_mana()
            })
    }

    /// Whether the merged permanent in `slot`, which has not lost every ability, still has `a`, an
    /// ability of a card under it. A copy that lost soulbond has that of no card under it either.
    #[cold]
    #[inline(never)]
    fn keeps_merged_ability(&self, t: &GameTable, slot: L::Slot, a: &Ability) -> bool {
        if (a.is_soulbond() || a.is_soulbond_other()) && self.copiable(slot).loses_soulbond(t) {
            return false;
        }
        !self.lost_beyond_mana(slot) || crate::filter::is_mana_ability(a)
    }

    /// The cards and faces under the merged permanent in `slot` whose abilities it has now
    /// ([`Copiable::merged_faces`]), from the top of the pile down: none for an object that is
    /// not a merged permanent, or one that lost all its abilities. One that kept only mana
    /// abilities ([`State::lost_beyond_mana`]) has only those of these faces. In a game with no card that
    /// merges, one test of the game's capability.
    #[inline]
    pub fn merged_faces_now<'s>(
        &'s self,
        t: &'s GameTable,
        slot: L::Slot,
    ) -> impl Iterator<Item = (L::Card, FaceIx)> + 's {
        self.merged_values(t, slot)
            .into_iter()
            .flat_map(move |values| values.merged_faces(t))
    }

    /// The rows of the table of grants that grant the object in `slot` an ability, row `k`
    /// in bit `k`: none off the battlefield.
    #[inline]
    pub fn granted_to(&self, slot: L::Slot) -> L::AbilityMask {
        self.battlefield_position(slot)
            .map_or_else(L::AbilityMask::default, |i| {
                debug_assert!(!self.flags.derived_dirty, "derived read while dirty");
                self.derived[i].granted
            })
    }

    /// The effects in effect that grant an ability, in the order their layer 6 changes
    /// applied, as the layers last applied: row `k` grants its ability to each permanent
    /// whose [`crate::object::Derived::granted`] has bit `k`.
    #[inline]
    pub fn grant_rows(&self) -> &[GrantRow<L>] {
        self.grants.rows.as_slice()
    }

    /// The row of the table of grants that the object in `slot`'s `k`th granted ability
    /// ([`ObjectAbility::Granted`]`(k)`) comes from, and its place in the table, if it has
    /// one. Lent rows are skipped.
    #[inline]
    pub fn granted_row(&self, slot: L::Slot, k: u8) -> Option<(usize, GrantRow<L>)> {
        let mut bits = self.granted_to(slot);
        let rows = self.grant_rows();
        let mut left = k;
        while !bits.is_empty() {
            let row = bits.lowest();
            bits = bits.without_lowest();
            if rows[row].is_lent() {
                continue;
            }
            if left == 0 {
                return Some((row, rows[row]));
            }
            left -= 1;
        }
        None
    }

    /// Whether the `k`th grant of this object is the first from that card and grant index
    /// with the same wording. An activation picker can offer that instance for all of them.
    pub fn first_grant_instance(&self, slot: L::Slot, k: u8) -> bool {
        self.granted_row(slot, k)
            .is_some_and(|(at, _)| self.first_grant_at(at, self.granted_to(slot)))
    }

    /// Whether a grant is the first of its card, grant index, wording and player among the
    /// selected rows. Only rows before `at` can duplicate it.
    pub fn first_grant_at(&self, at: usize, selected: L::AbilityMask) -> bool {
        let rows = self.grant_rows();
        let grant = rows[at];
        let mut earlier = L::AbilityMask::from_bits(selected.bits() & ((1 << at) - 1));
        while !earlier.is_empty() {
            let previous = rows[earlier.lowest()];
            earlier = earlier.without_lowest();
            if previous.as_grant_ref() == Some(grant.grant_ref())
                && self.grant_words(previous) == self.grant_words(grant)
                && self.grant_player(previous) == self.grant_player(grant)
            {
                return false;
            }
        }
        true
    }

    /// The ability the object in `slot`'s `k`th granted ability ([`ObjectAbility::Granted`])
    /// is, if it has one: the card it is printed on and its place among that card's grants.
    #[inline]
    pub fn granted_ability(&self, slot: L::Slot, k: u8) -> Option<GrantRef<L>> {
        self.granted_row(slot, k).map(|(_, row)| row.grant_ref())
    }

    /// The text changes of the object that supplies the ability's wording. A text change on
    /// the holder applies to its own and merged text (see CR 612.1). A grant reads the
    /// wording of its grantor. A lent ability reads the text of a card in exile or a
    /// graveyard as printed, and a permanent's as that permanent reads it ([CR 612.3]): "any abilities that are granted to an object
    /// can't be modified by text-changing effects that affect that object."
    ///
    /// [CR 612.3]: https://yawgatog.com/resources/magic-rules/#R6123
    #[inline]
    pub fn ability_words(
        &self,
        t: &GameTable,
        slot: L::Slot,
        ability: ObjectAbility,
    ) -> vellum_card::Words {
        match ability {
            ObjectAbility::Own(_) | ObjectAbility::Merged(..) => self.words_of(slot),
            ObjectAbility::Granted(k) => self
                .granted_row(slot, k)
                .map_or(vellum_card::Words::NONE, |(_, row)| self.grant_words(row)),
            // The ability is given to a card, whose text no effect changes, and it reads its
            // own words as printed (see CR 612.3).
            ObjectAbility::CardGrant(_) => vellum_card::Words::NONE,
            ObjectAbility::Lent(row, k) => self.lent_words(t, row, k),
        }
    }

    /// [`State::ability_words`] for a grant whose row is already known.
    pub fn grant_words(&self, row: GrantRow<L>) -> vellum_card::Words {
        if row.is_lent() {
            return vellum_card::Words::NONE;
        }
        self.grant_source_words(row.source)
    }

    /// The player who alone may activate `ability` of the object in `slot`, which says "Only you may
    /// activate this ability" ([`vellum_card::Ability::only_granter`]): the controller of the effect
    /// that grants it (see [CR 109.5]), or of the permanent whose static ability does. None for an
    /// ability that nothing grants.
    ///
    /// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
    #[cold]
    #[inline(never)]
    pub fn granter(&self, slot: L::Slot, ability: ObjectAbility) -> Option<Seat> {
        let ObjectAbility::Granted(k) = ability else {
            return None;
        };
        let (_, row) = self.granted_row(slot, k)?;
        if let GrantSource::Permanent(grantor) = row.source {
            return Some(self.controller(grantor));
        }
        self.grant_player(row)
    }

    /// The wording supplied by a continuous effect that grants an ability.
    pub fn grant_source_words(&self, source: GrantSource<L>) -> vellum_card::Words {
        match source {
            GrantSource::Permanent(grantor) => self.words_of(grantor),
            GrantSource::Counter | GrantSource::Sticker(_) => vellum_card::Words::NONE,
            GrantSource::Effect(index) => match self.layer_effects().nth(index.into()) {
                Some((
                    _,
                    _,
                    crate::effects::LayerChange::Grant(_, words)
                    | crate::effects::LayerChange::GrantAbout { words, .. },
                )) => words,
                _ => vellum_card::Words::NONE,
            },
        }
    }

    /// The player that an ability granted by `row` is about
    /// ([`crate::effects::LayerChange::GrantAbout`]): "the player who cast [this spell]", or the one
    /// player who may activate it. None where the spell was not cast, and for any other ability.
    #[cold]
    pub fn grant_player(&self, row: GrantRow<L>) -> Option<Seat> {
        let GrantSource::Effect(index) = row.source else {
            return None;
        };
        match self.layer_effects().nth(index.into()) {
            Some((_, _, crate::effects::LayerChange::GrantAbout { player, .. })) => Some(player),
            _ => None,
        }
    }

    /// The player who cast the spell in `slot`, whoever controls it now (see [CR 112.2]): "A spell's
    /// controller is, by default, the player who put it on the stack." None for a copy that was not
    /// cast (see [CR 707.10]): "a copy of a spell isn't cast". A game asks only with
    /// [`crate::Capability::RemembersCast`], which has a cast copy of a card remember it.
    ///
    /// [CR 112.2]: https://yawgatog.com/resources/magic-rules/#R1122
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    #[cold]
    pub fn caster_of(&self, slot: L::Slot) -> Option<Seat> {
        let spell = self.object(slot);
        (spell.zone() == vellum_card::Zone::Stack && (!spell.is_token() || self.was_cast(slot)))
            .then(|| self.spell_taken_from(slot).unwrap_or(spell.base_controller))
    }
}

/// The abilities an object has now, from [`State::abilities`].
#[derive(Clone)]
pub struct Abilities<'s, L: Layout> {
    state: &'s State<L>,
    slot: L::Slot,
    /// The abilities yet to come of the face up, then of each merged face in turn.
    own: std::slice::Iter<'static, Ability>,
    /// The index on its face of the next of `own`.
    index: u8,
    /// Which face `own` walks: 0 or [`OWN_ONLY`] for the face up, [`HALF`] for the other half
    /// of a split card off the stack ([`Copiable::other_half_abilities`]), then `k + 1` for
    /// the merged face at place `k` ([`Copiable::merged_faces`]), and [`DONE`] once none is
    /// left. [`LENDING`] marks that all ordinary grants have been yielded as well.
    /// [`OWN_ONLY`] is a game with no card that merges and no split card, where no
    /// other half or merged face follows. The other half is a value of this byte rather than a
    /// field of its own, so that making and walking the iterator, which every caller inlines,
    /// does no more work in a game with no split card (a separate flag measured +0.07% on the
    /// count gate's rollouts).
    place: u8,
    /// Some permanent lost an ability, so each of `own` is asked whether this one has it.
    check_lost: bool,
    /// The rows of the table of grants yet to come that grant the object an ability, row `k`
    /// in bit `k` ([`State::granted_to`]).
    granted: L::AbilityMask,
    /// The `k` of [`ObjectAbility::Granted`] of the next of `granted`.
    next_grant: u8,
    /// The `k` of [`ObjectAbility::Lent`] of the lowest remaining lent row in `granted`.
    next_lent: u8,
    table: &'s GameTable,
}

/// [`Abilities::place`] in a game with no card that merges and no split card.
const OWN_ONLY: u8 = 0x80;

/// [`Abilities::place`] while `own` walks the other half of a split card off the stack,
/// which the out-of-line part walks, so it is not 0 and below [`OWN_ONLY`]. No merged face
/// has this place.
const HALF: u8 = OWN_ONLY - 1;

/// [`Abilities::place`] once no merged face is left.
const DONE: u8 = u8::MAX;

/// [`Abilities::place`] while walking only lent rows.
const LENDING: u8 = DONE - 1;

impl<L: Layout> Abilities<'_, L> {
    /// The next ability of the other half of a split card off the stack, in a game with a
    /// split card, or of a card under a merged permanent, in a game with a card that merges.
    /// Out of line: most objects are neither, and most games have no such card.
    #[cold]
    #[inline(never)]
    fn next_merged(&mut self) -> Option<(ObjectAbility, &'static Ability)> {
        // The other half of a split card off the stack goes on from the face's own: the card
        // has one text box with each half's abilities in it (see CR 709.4c).
        if self.place == 0 && self.table.can(Capability::Split) {
            self.own = (self.state.copiable(self.slot))
                .other_half_abilities(self.table)
                .iter();
            self.place = HALF;
        }
        if self.place == HALF {
            for ability in self.own.by_ref() {
                let index = AbilityIx::new(self.index);
                self.index += 1;
                if !self.check_lost || self.state.has_ability(self.slot, index) {
                    return Some((ObjectAbility::Own(index), ability));
                }
            }
            // The merged faces come next, as they do after the face's own.
            self.place = 0;
        }
        if self.place == 0 && self.state.merged_values(self.table, self.slot).is_none() {
            self.place = DONE;
            return None;
        }
        loop {
            if self.place > 0
                && let Some(ability) = self.own.next()
            {
                let index = AbilityIx::new(self.index);
                self.index += 1;
                if !self
                    .state
                    .keeps_merged_ability(self.table, self.slot, ability)
                {
                    continue;
                }
                if defines_pt(ability)
                    && self
                        .state
                        .text_values(self.slot)
                        .merged_faces_with_pt_omission(self.table)
                        .nth(usize::from(self.place - 1))
                        .is_some_and(|(_, _, omits_pt)| omits_pt)
                {
                    continue;
                }
                let merged = ObjectAbility::Merged(self.place - 1, index);
                if self.state.grants.any_loss
                    && (self.state.merged_ability(self.table, self.slot, merged)).is_none()
                {
                    continue;
                }
                return Some((merged, ability));
            }
            let next = self.state.text_values(self.slot).merged_face(self.place);
            let Some((card, face)) = next.filter(|_| self.place + 1 < HALF) else {
                self.place = DONE;
                return None;
            };
            self.place += 1;
            self.own = self.table.def(card).face(face).abilities.iter();
            self.index = 0;
        }
    }
}

impl<L: Layout> Abilities<'_, L> {
    /// The next ability other objects granted the object, from the lowest non-lent row left in
    /// `granted`, or, once all normal granted rows have been yielded, from the lent rows left
    /// in `granted` ([`Self::next_lent`]).
    #[inline(never)]
    fn next_granted(&mut self) -> Option<(ObjectAbility, &'static Ability)> {
        if self.state.grants.only_lent {
            self.place = LENDING;
            return self.next_lent();
        }
        let row = self.state.grant_rows()[self.granted.lowest()];
        if let Some(ability) = row.ability(self.table) {
            self.granted = self.granted.without_lowest();
            return Some(self.number_grant(ability));
        }
        self.next_grant_past_lent()
    }

    /// Assigns the ordinal among normal grants, counting each instance.
    #[inline]
    fn number_grant(&mut self, ability: &'static Ability) -> (ObjectAbility, &'static Ability) {
        let k = self.next_grant;
        self.next_grant += 1;
        (ObjectAbility::Granted(k), ability)
    }

    /// Keeps the leading lent rows for later while looking for the next normal grant.
    #[cold]
    #[inline(never)]
    fn next_grant_past_lent(&mut self) -> Option<(ObjectAbility, &'static Ability)> {
        let rows = self.state.grant_rows();
        let mut scan = self.granted.without_lowest();
        while !scan.is_empty() {
            let row = scan.lowest();
            scan = scan.without_lowest();
            if let Some(ability) = rows[row].ability(self.table) {
                self.granted = self.granted.without_row(row);
                return Some(self.number_grant(ability));
            }
        }
        self.place = LENDING;
        self.next_lent()
    }

    /// The next ability lent to the object from the lent rows left in `granted`. Out of line:
    /// only a game with a lending card comes here.
    #[inline(never)]
    fn next_lent(&mut self) -> Option<(ObjectAbility, &'static Ability)> {
        while !self.granted.is_empty() {
            let row = self.granted.lowest();
            let k = self.next_lent;
            // The numbering of a row's abilities ends here. Only a crowd of permanents that lend
            // to each other comes this far, each with the abilities many times over.
            if k < u8::MAX
                && let Some((card, face, index, ability)) =
                    self.state.lent_in_row(self.table, row, k)
            {
                self.next_lent += 1;
                if (self.state).lost_loan(self.slot, row, (card, face, index), usize::MAX) {
                    continue;
                }
                let row = u8::try_from(row).expect("grant rows under 256");
                return Some((ObjectAbility::Lent(row, k), ability));
            }
            self.granted = self.granted.without_lowest();
            self.next_lent = 0;
        }
        None
    }
}

impl<L: Layout> Iterator for Abilities<'_, L> {
    type Item = (ObjectAbility, &'static Ability);

    #[inline]
    fn next(&mut self) -> Option<Self::Item> {
        if self.place & !OWN_ONLY == 0 {
            for ability in self.own.by_ref() {
                let index = AbilityIx::new(self.index);
                self.index += 1;
                if !self.check_lost || self.state.has_ability(self.slot, index) {
                    return Some((ObjectAbility::Own(index), ability));
                }
            }
        }
        if self.place < OWN_ONLY
            && let Some(merged) = self.next_merged()
        {
            return Some(merged);
        }
        if self.granted.is_empty() {
            return None;
        }
        if self.place == LENDING {
            self.next_lent()
        } else {
            self.next_granted()
        }
    }
}
