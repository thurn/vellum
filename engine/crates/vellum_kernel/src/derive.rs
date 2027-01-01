//! The derived cache: the layers' results, which the rules compute and the kernel stores
//! (architecture §9; the crate's contract, "Mutators").
//!
//! Implements: none. Stores the results calculated by the layers.
//!
//! A mutator that changes a layer input marks the cache stale. [`State::rederive`] then
//! lends it to the one function that fills it, `vellum_engine`'s `layers::refresh`, and the
//! cache is current again once that function finishes. Nothing else writes the cache or
//! clears the mark; [`State::forget_derived`] sets it with no change, for a recompute to
//! compare against.

use std::ops::Deref;

use vellum_card::{AbilityIx, FaceIx};

use crate::bitboard::Bitboard;
use crate::definition::Definition;
use crate::event::{Listens, Replaces};
use crate::ids::SlotId;
use crate::layout::{Layout, PerPlayer, Queue, Table};
use crate::object::{AbilityMask, Derived, Flag, GrantRow, Object};
use crate::protection::Protections;
use crate::rule_changes::Rules;
use crate::state::State;
use crate::static_ability::Inputs;
use crate::table::{GameTable, LayerFace};

/// The stale cache, lent by [`State::rederive`] to be filled. It reads as the [`State`] it
/// borrows.
pub struct Rederive<'a, L: Layout>(&'a mut State<L>);

/// Which layer results may change the mana their permanents can make.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ManaChanges(u8);

impl ManaChanges {
    /// `printed` covers losses, changes to intrinsic mana, and merged faces.
    /// `granted` covers rows in the grants table that can supply a mana ability.
    pub fn new(printed: bool, granted: bool) -> Self {
        Self(u8::from(printed) | (u8::from(granted) << 1))
    }

    #[inline]
    pub(crate) fn any(self) -> bool {
        self.0 != 0
    }

    #[inline]
    pub(crate) fn printed(self) -> bool {
        self.0 & 1 != 0
    }
}

impl<L: Layout> State<L> {
    /// Lends the derived cache to be filled, if a change since it was last stored may have
    /// changed a layer result; otherwise nothing, and the cache is current.
    #[inline]
    pub fn rederive(&mut self) -> Option<Rederive<'_, L>> {
        if !self.flags.derived_dirty {
            return None;
        }
        Some(Rederive(self))
    }

    /// Marks the layer results stale, so the next refresh computes them again from base:
    /// for the reference check, which compares the two, and the tests of the invariants. It
    /// can cause a recompute and nothing else, so it needs no event.
    #[doc(hidden)]
    #[inline]
    pub fn forget_derived(&mut self) {
        self.flags.derived_dirty = true;
    }
}

impl<L: Layout> Deref for Rederive<'_, L> {
    type Target = State<L>;

    #[inline]
    fn deref(&self) -> &State<L> {
        self.0
    }
}

impl<L: Layout> Rederive<'_, L> {
    /// The state, for a kernel module that stores what it finds beside the layer results.
    #[inline]
    pub(crate) fn state_mut(&mut self) -> &mut State<L> {
        self.0
    }

    /// The layer results so far, one for each permanent, in battlefield order: what the
    /// layers applied until now made of each, for an effect that finds what it applies to
    /// against them.
    #[inline]
    pub fn rows(&self) -> &[Derived<L>] {
        &self.0.derived.as_slice()[..self.0.battlefield.len()]
    }

    /// Whether the permanent at battlefield position `i` has the ability at `ability` of its
    /// face, as the layers applied so far left it: [`State::has_ability`] for the layers'
    /// own reads, before the results are stored.
    #[inline]
    pub fn has_ability_so_far(&self, i: usize, ability: AbilityIx) -> bool {
        !{ self.rows()[i].lost }.contains(ability)
    }

    /// Sets the effects that reach objects off the battlefield ([`crate::query::zone_characteristics`]) to
    /// `reaching`, in the order they apply. [`Full`] past [`crate::query::zone_characteristics::ELSEWHERE`] in
    /// a fixed layout, with the list holding those that fit.
    ///
    /// [`Full`]: crate::fixed::Full
    pub fn reach(
        &mut self,
        reaching: impl IntoIterator<Item = crate::query::zone_characteristics::Reach<L>>,
    ) -> Result<(), crate::fixed::Full> {
        self.0.elsewhere.clear();
        reaching
            .into_iter()
            .try_for_each(|reach| self.0.elsewhere.push(reach))
    }

    /// Empties the table of grants, for a run of the layers to write again
    /// ([`State::grant_rows`]).
    #[inline]
    pub fn clear_grants(&mut self) {
        if !self.0.grants.rows.is_empty() {
            self.0.grants.mana = L::AbilityMask::default();
            self.0.grants.fixed_kinds = 0;
            self.0.grants.only_lent = false;
            self.0.grants.any_loss = false;
            self.0.grants.rows.clear();
            // The index is of the rows of the last run ([`State::index_lent_abilities`]).
            self.0.grants.spans.clear();
            self.0.grants.lent.clear();
        }
    }

    /// Adds `row` to the table of grants, after those so far, and returns its place: the bit
    /// of each permanent's [`Derived::granted`] that it grants the ability to. The counters of
    /// every permanent share one row ([`crate::state::GrantSource::Counter`]). [`Full`] past
    /// [`crate::state::GRANTS`] in a fixed layout, or past the width of the layout's mask.
    ///
    /// [`Full`]: crate::fixed::Full
    #[inline]
    pub fn add_grant(&mut self, row: GrantRow<L>) -> Result<usize, crate::fixed::Full> {
        if row.source == crate::state::GrantSource::Counter
            && let Some(k) = self.0.grants.rows.iter().position(|had| *had == row)
        {
            return Ok(k);
        }
        let k = self.0.grants.rows.len();
        if k >= L::AbilityMask::WIDTH {
            return Err(crate::fixed::Full::here());
        }
        self.0.grants.rows.push(row)?;
        self.0.grants.any_loss |= row.is_loss();
        Ok(k)
    }

    /// Removes the rows of the table of grants past the first `len`: for a trial of an
    /// effect, which puts the results back as they were ([`Rederive::results`]).
    #[inline]
    pub fn truncate_grants(&mut self, len: usize) {
        while self.0.grants.rows.len() > len {
            self.0.grants.rows.pop();
        }
    }

    /// What `read` finds of the layer results so far, for an effect that reads a permanent's
    /// protection as it applies: the queries read those results as they will read the stored ones.
    #[cold]
    #[inline(never)]
    pub fn colors_so_far(
        &mut self,
        read: &dyn Fn(&State<L>) -> vellum_card::Colors,
    ) -> vellum_card::Colors {
        let dirty = std::mem::replace(&mut self.0.flags.derived_dirty, false);
        let lost = std::mem::replace(&mut self.0.flags.abilities_lost, true);
        let colors = read(self.0);
        self.0.flags.derived_dirty = dirty;
        self.0.flags.abilities_lost = lost;
        colors
    }

    /// A hash of the abilities that `row`, a row of an effect that lends abilities and has not
    /// applied yet, would lend against the layer results so far. Two hashes differ if another
    /// effect applied between them changed what the row lends (see CR 613.8a).
    #[cold]
    #[inline(never)]
    pub fn lending_so_far(&mut self, t: &GameTable, row: GrantRow<L>) -> u64 {
        // The queries read the results so far as they will read the stored ones.
        let dirty = std::mem::replace(&mut self.0.flags.derived_dirty, false);
        let lost = std::mem::replace(&mut self.0.flags.abilities_lost, true);
        let lending = self.0.lending_now(t, row);
        self.0.flags.derived_dirty = dirty;
        self.0.flags.abilities_lost = lost;
        lending
    }

    /// Stores which grant rows can make mana and returns whether any do. Called after
    /// the layers finish in games with a mana grant or an ability that lends abilities.
    #[inline(never)]
    pub fn summarize_granted_mana(&mut self, t: &crate::table::GameTable) -> bool {
        let lends = self.0.grant_rows().iter().any(|row| row.is_lent());
        if lends {
            self.0.index_lent_abilities(t);
        }
        self.0.grants.summarize_mana(t);
        // Keep the same flag across layouts when only one could cache a long lending row.
        lends || !self.0.grants.mana.is_empty()
    }

    /// Gives each permanent that borrows the abilities of others on the battlefield
    /// ([`vellum_card::LentFrom::Battlefield`]) the mana abilities their basic land types make
    /// (see CR 305.6), which are on no face, and returns whether any did. Called after the
    /// layers finish in games with an ability that lends abilities.
    #[inline]
    pub fn lend_land_mana(&mut self, t: &crate::table::GameTable) -> bool {
        self.0.grant_rows().iter().any(|row| row.is_lent()) && self.lend_land_mana_of(t)
    }

    /// Makes the abilities that layer 6 left each permanent readable as they will be once the
    /// results are stored (see [CR 613.1f]), for the effects of layer 7 that ask for a mana ability
    /// ([`State::has_mana_ability`]). [`Rederive::resume`] ends it, before the results are read as
    /// anything but the abilities and what the layers before gave.
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    #[cold]
    #[inline(never)]
    pub fn settle_abilities(&mut self, t: &crate::table::GameTable) {
        self.0.flags.abilities_lost = true;
        self.0.flags.mana_changed = ManaChanges::new(true, true);
        if self.0.grant_rows().iter().any(|row| row.is_lent()) {
            self.0.index_lent_abilities(t);
            self.lend_land_mana_of(t);
        }
        self.0.flags.derived_dirty = false;
    }

    /// Goes on with the layers after [`Rederive::settle_abilities`]: the results are stale again
    /// until they are stored.
    pub fn resume(&mut self) {
        self.0.flags.derived_dirty = true;
    }

    #[cold]
    #[inline(never)]
    fn lend_land_mana_of(&mut self, t: &crate::table::GameTable) -> bool {
        // Every layer has applied, so the results are read as they will be stored.
        let dirty = std::mem::replace(&mut self.0.flags.derived_dirty, false);
        let lent: Vec<_> = (self.0.grant_rows().iter().enumerate())
            .filter(|(_, row)| row.is_lent())
            .filter_map(|(k, _)| Some((k, self.0.lent_land_mana(t, k)?)))
            .collect();
        self.0.flags.derived_dirty = dirty;
        for &(k, mana) in &lent {
            for row in self.results() {
                if row.granted.has_row(k) {
                    row.keywords = { row.keywords }.union(mana);
                }
            }
        }
        !lent.is_empty()
    }

    /// Starts each row at the permanent's printed values. Visits ordinary front faces
    /// without layer effects and stops at the first permanent that needs individual listing.
    /// The row at that position is initialized too, ready for copy exceptions.
    #[inline]
    pub fn initialize_printed_until(
        &mut self,
        t: &GameTable,
        start: usize,
        mut visit: impl FnMut(L::Slot, &Object<L>, &LayerFace),
    ) -> Option<usize> {
        let s = &mut *self.0;
        let slots = s.battlefield.as_slice();
        let rows = &mut s.derived.as_mut_slice()[start..slots.len()];
        for (offset, (&slot, row)) in slots[start..].iter().zip(rows).enumerate() {
            let object = &s.objects[slot.index()];
            if object.face() == FaceIx::FRONT {
                let face = t.front_layer_face(object.card);
                *row = face.row();
                row.controller = object.base_controller;
                if !object.flags().has(Flag::Copy) && !face.facts.has_layer_effect() {
                    visit(slot, object, face);
                    continue;
                }
            } else {
                *row = Self::other_printed_row(t, object);
            }
            return Some(start + offset);
        }
        None
    }

    #[cold]
    #[inline(never)]
    fn other_printed_row(t: &GameTable, object: &Object<L>) -> Derived<L> {
        let definition = Definition::of_object(object);
        let face = definition.face(t);
        Derived {
            power: L::Pt::from(face.power.unwrap_or(0)),
            toughness: L::Pt::from(face.toughness.unwrap_or(0)),
            types: face.types,
            supertypes: face.supertypes,
            colors: face.colors,
            controller: object.base_controller,
            protection: Protections::NONE,
            keywords: face.keywords,
            subtypes: definition.subtypes(t),
            granted: Default::default(),
            lost: Default::default(),
        }
    }

    /// The layer results to write, one for each permanent, in battlefield order.
    #[inline]
    pub fn results(&mut self) -> &mut [Derived<L>] {
        let len = self.0.battlefield.len();
        &mut self.0.derived.as_mut_slice()[..len]
    }

    /// Stores the results as current, with `listening`, the kinds of event the permanents have
    /// triggered abilities for, `replacing`, the kinds of event their static abilities replace,
    /// and `rules`, the rules their static abilities change for each
    /// player, by seat ([`State::rule_applies`]), `inputs`, what the permanents' static
    /// abilities read that no layer writes ([`Inputs`]), `removed`, whether an effect that
    /// removes abilities applied, for [`State::has_ability`], and `mana_changes`, which layer
    /// results can change a permanent's mana, for [`State::makes_card_mana`].
    /// It notes whether any permanent is face down, for [`State::any_face_down`], and that the
    /// state triggers are due to be matched ([`State::states_due`]).
    /// Control is settled now, so each face-down
    /// permanent's controller sees it from here on (see [CR 708.5]): "At any time, you may look at ...
    /// a face-down permanent you control".
    ///
    /// [CR 708.5]: https://yawgatog.com/resources/magic-rules/#R7085
    #[inline]
    pub fn finish(
        self,
        (listening, replacing): (Listens, Replaces),
        rules: PerPlayer<L, Rules>,
        inputs: Inputs,
        removed: bool,
        mana_changes: ManaChanges,
        face_down: Bitboard<L::Slot>,
    ) {
        let s = self.0;
        s.listening = listening;
        s.replacing = replacing;
        s.static_rules = rules;
        s.layer_inputs = inputs;
        for slot in face_down.iter() {
            let i = s.battlefield_position(slot).expect("a face-down permanent");
            let controller = s.derived[i].controller;
            s.knowledge[controller.index()].insert(slot);
            if let Some(sharer) = s.sharer(controller) {
                s.knowledge[sharer.index()].insert(slot);
            }
        }
        s.flags.abilities_lost = removed;
        s.flags.mana_changed = mana_changes;
        s.flags.face_down = !face_down.is_empty();
        s.flags.derived_dirty = false;
        // A stored result may change a state trigger's condition ([`State::states_due`]).
        s.states_due = true;
    }
}
