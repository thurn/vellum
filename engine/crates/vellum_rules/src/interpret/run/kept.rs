//! What an instruction keeps for the later instructions of the same effect.
//!
//! Implements: none. The references that read these cite their rules.

use super::Run;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::interpret::Outcome;
use crate::interpret::scene::{DieGroup, Sacrificed};
use crate::layout::Layout;
use crate::state::ObjectRef;
use crate::table::Capability;
use vellum_card::Effect;

impl<L: Layout> Run<'_, '_, L> {
    /// Keeps what an instruction sacrificed for the rest of the effect.
    pub(crate) fn keep_sacrificed(&mut self, sacrificed: Sacrificed<L>) {
        self.registers.sacrificed = Some(Box::new(sacrificed));
    }

    /// What the effect may still ask of the permanents in `slots`, which it is about to have
    /// sacrificed, by an instruction or to pay a cost ([`vellum_card::Objects::Sacrificed`]):
    /// "you may pay {2} and sacrifice an Aura ... When you sacrifice an Aura this way, ... a token
    /// that's a copy of that Aura". Their last-known information is recorded too, so that a
    /// reflexive ability can copy them (see CR 608.2h). `None` in a game with no card that asks.
    /// [`Run::keep_sacrificed`] keeps it once they are sacrificed.
    pub(crate) fn sacrificing(
        &mut self,
        slots: Bitboard<L::Slot>,
    ) -> Result<Option<Sacrificed<L>>, Full> {
        if !self.game().table.can(Capability::ReadsPaid) {
            return Ok(None);
        }
        let game = self.game();
        // Paying the mana may have tapped or removed what a layer reads.
        layers::refresh(game.state, game.table, game.sink)?;
        let mut permanents = game.state.permanents_in(slots);
        let (mut departed, mut refs) = (Vec::new(), Vec::new());
        while let Some(permanent) = game.state.next_permanent(&mut permanents) {
            departed.push((permanent.into(), game.state.x_of(permanent.slot())));
            refs.push((permanent.into(), game.state.multiplicity(permanent.slot())));
            game.state.record_last_known(game.table, permanent)?;
        }
        let mut sacrificed = self.scene().sacrificing(slots);
        sacrificed.departed = departed;
        sacrificed.refs = refs;
        Ok(Some(sacrificed))
    }

    /// The permanents last sacrificed, each with the X it had, for a reflexive ability
    /// to carry ([`Run::sacrificing`]).
    pub(crate) fn sacrificed_departed(&self) -> &[(ObjectRef<L>, L::Count)] {
        (self.registers.sacrificed.as_ref()).map_or(&[], |kept| kept.departed.as_slice())
    }

    /// Keeps the total power and toughness of a group just chosen, for the rest of the effect
    /// ([`vellum_card::CopyChange::GroupPowerToughness`]).
    pub(crate) fn keep_group_pt(&mut self, totals: (i64, i64)) {
        self.registers.group_pt = Some(totals);
    }

    /// The totals [`Run::keep_group_pt`] kept.
    pub(crate) fn group_pt(&self) -> Option<(i64, i64)> {
        self.registers.group_pt
    }

    /// Keeps the source of damage that [`vellum_card::ChoiceEffect::ChooseSource`] chose, if any, for
    /// the rest of the effect.
    pub(crate) fn keep_damage_source(&mut self, source: Option<ObjectRef<L>>) {
        self.registers.damage_source = source;
    }

    /// The source [`Run::keep_damage_source`] kept.
    pub(crate) fn damage_source(&self) -> Option<ObjectRef<L>> {
        self.registers.damage_source
    }

    /// Keeps the permanents whose abilities an instruction countered
    /// ([`vellum_card::Objects::CounteredSources`]), and all those whose abilities it tried to counter
    /// ([`vellum_card::Objects::SourcesToCounter`]).
    pub(crate) fn keep_counter_sources(
        &mut self,
        countered: Bitboard<L::Slot>,
        named: Bitboard<L::Slot>,
    ) {
        self.registers.countered_sources = countered;
        self.registers.sources_to_counter = named;
    }

    /// Keeps the players who did not pay what an instruction offered each of them, for the rest of
    /// the effect ([`vellum_card::Players::Unpaid`]).
    pub(crate) fn keep_unpaid(&mut self, unpaid: PlayerSet) {
        self.registers.unpaid = unpaid;
    }

    /// Keeps the players who revealed the highest number and those who did not reveal the lowest, for
    /// the rest of the effect ([`vellum_card::Players::WithNumber`]).
    pub(crate) fn keep_number_ranks(&mut self, highest: PlayerSet, not_lowest: PlayerSet) {
        self.registers.highest_number = highest;
        self.registers.not_lowest_number = not_lowest;
    }

    /// Keeps the two results that one player's group of dice came to, or none for any other group,
    /// until [`vellum_card::ChoiceEffect::AssignPair`] takes them.
    pub(crate) fn keep_rolled_pair(&mut self, pair: Option<[u8; 2]>) {
        self.registers.rolled_pair = pair;
    }

    /// Takes the results [`Run::keep_rolled_pair`] kept, so that nothing assigns them twice.
    pub(crate) fn take_rolled_pair(&mut self) -> Option<[u8; 2]> {
        self.registers.rolled_pair.take()
    }

    /// Keeps the players tied for the highest result of a group of dice, for the rest of the effect
    /// ([`vellum_card::Players::HighestRollers`]).
    pub(crate) fn keep_highest_rollers(&mut self, highest: PlayerSet) {
        self.registers.highest_rollers = highest;
    }

    /// Keeps what a group of dice came to, for the rest of the effect ([`Self::rolled`]).
    pub(crate) fn keep_rolled(&mut self, total: u32) {
        self.registers.rolled = total;
    }

    /// Carries out `effects` as what follows the roll of `group`, which they read, and leaves the
    /// group of an enclosing roll as it was (see CR 706.3b: each roll and what is based on its
    /// result "are all part of one ability").
    pub(crate) fn after_dice(
        &mut self,
        group: DieGroup,
        before: Outcome<L>,
        effects: &'static [Effect],
    ) -> Result<Outcome<L>, Stop> {
        let outer = std::mem::replace(&mut self.registers.die_group, group);
        let outcome = self.carry_out_sequence_after(before, effects);
        self.registers.die_group = outer;
        outcome
    }

    /// What the last group of dice of this resolution came to
    /// ([`vellum_card::ChoiceEffect::ResultTable`]), 0 before one.
    pub(crate) fn rolled(&self) -> u32 {
        self.registers.rolled
    }

    /// Keeps the players an instruction to sacrifice or to discard found nothing for, for the
    /// rest of the effect ([`vellum_card::Players::Unable`]).
    pub(crate) fn keep_unable(&mut self, unable: PlayerSet) {
        self.registers.unable = unable;
    }

    /// Adds `tapped`, which an instruction to tap has just tapped, to what the effect has
    /// tapped ([`vellum_card::Objects::Tapped`]).
    pub(crate) fn keep_tapped(&mut self, tapped: L::Slot) {
        let tapped = self.game.state.object_ref(tapped);
        self.registers.tapped.push(tapped);
    }

    /// Adds `created`, the tokens an instruction has just created, to what the effect has
    /// created ([`vellum_card::Objects::CreatedThisWay`]), in a game with a card that reads it.
    pub(crate) fn keep_created(&mut self, created: Bitboard<L::Slot>) {
        if !self.game.table.can(Capability::ReadsKeptObjects) {
            return;
        }
        let s = &*self.game.state;
        for slot in created.one_per_stack().sorted(|slot| slot) {
            self.registers.created.push(s.object_ref(slot));
        }
    }

    /// Keeps `milled`, where they are now, as what the last instruction to mill milled
    /// ([`vellum_card::Objects::Milled`]).
    pub(crate) fn keep_milled(&mut self, milled: Bitboard<L::Slot>) {
        let s = &*self.game.state;
        self.registers.milled = milled.one_per_stack().fold(Vec::new(), |mut kept, slot| {
            kept.push(s.object_ref(slot));
            kept
        });
    }

    /// Sets how many creatures were chosen before the one being modified
    /// ([`vellum_card::Amount::ChosenBefore`]).
    pub(crate) fn keep_chosen_before(&mut self, before: L::Count) {
        self.registers.chosen_before = before;
    }

    /// Keeps how many cards a surveil left on top of a library, for the rest of the effect
    /// ([`vellum_card::Amount::KeptOnTop`]).
    pub(crate) fn keep_kept_on_top(&mut self, kept: L::Count) {
        self.registers.kept_on_top = kept;
    }

    /// Keeps cards among `destroyed` in a graveyard and pre-move refs that left (see CR 608.2h).
    pub(crate) fn keep_destroyed(
        &mut self,
        destroyed: Bitboard<L::Slot>,
        refs: &[(crate::state::ObjectRef<L>, u64)],
    ) {
        self.registers
            .keep_destroyed(self.game.state, destroyed, refs);
    }
}

/// Whether `ability` has a target deal damage ([`vellum_card::DamageInstruction::DealDamageFrom`]), which it may do after
/// destroying it.
pub(super) fn deals_from_a_target(ability: &vellum_card::Ability) -> bool {
    matches!(ability.body(), vellum_card::Behavior::Data(effect) if effect.any(&|instruction| {
        matches!(instruction, vellum_card::Effect::Damage(vellum_card::DamageInstruction::DealDamageFrom { from: vellum_card::Objects::Target(_), .. }))
    }))
}
