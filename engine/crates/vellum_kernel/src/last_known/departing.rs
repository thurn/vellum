//! The recorders of what an object about to leave its zone or phase out was, for whatever may
//! still ask it afterward.
//!
//! Implements: none. Stores snapshots requested by the rules.

use vellum_card::{Keywords, Zone};

use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue};
use crate::object::ObjectRef;
use crate::reference::Spell;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::table::{Capabilities, Capability, GameTable};
use crate::trackers::Tracker;

/// The capabilities under which a departing object's last known information may be needed
/// ([`State::record_departing_sources`]).
const DEPARTING_SOURCES: Capabilities = Capabilities::any_of([
    Capability::ReadsFormerAttachments,
    Capability::PlayerAttachments,
    Capability::ReadsBlocks,
    Capability::ReadsPaid,
    Capability::Lifelink,
    Capability::Deathtouch,
    Capability::DamageKeywords,
    Capability::Hexproof,
    Capability::EnteredThisTurn,
    Capability::CarriesEntrants,
    Capability::DamageTriggersReadSource,
    Capability::ShieldsReadSource,
    Capability::RecordsDamageSources,
    Capability::DamageByControlledSource,
    Capability::NoncombatDamageByColor,
    Capability::CountsCreatureDealers,
    Capability::NotesForSource,
    Capability::CopiesToEnter,
    Capability::ReadsDepartedCosts,
    Capability::AbilityTriggers,
    Capability::ReadsMovedPermanents,
]);

impl<L: Layout> State<L> {
    /// Records what the objects in `slots`, about to move, may still be asked once they have:
    /// the damage abilities and controller of a source ([`State::record_damage_source`])
    /// and an ability source's colors for hexproof from them
    /// ([`State::record_target_source`]) in a game with hexproof, what a card a cost chose
    /// was ([`State::record_paid_card`]), all of a permanent that a "one or more permanents enter"
    /// ability carries, the controller and colors of an ability's source in a game that asks whose
    /// sources dealt damage or whose ability triggered ([`State::record_waiting_source`]), and, in a game that asks, all of a
    /// permanent that entered this turn, which its tracker forgets as it leaves, or in a game whose
    /// damage triggers or prevention shields ask what a source is. The waiting abilities of a
    /// permanent with notes carry its last life total or creature types
    /// ([`State::keep_notes`]). A game with none of them pays one test.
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
            if t.can(Capability::ReadsBlocks) {
                self.record_blocks(slot)?;
            }
            if t.can_any(
                const {
                    Capabilities::any_of([
                        Capability::Deathtouch,
                        Capability::Lifelink,
                        Capability::DamageKeywords,
                    ])
                },
            ) {
                self.record_damage_source(t, slot)?;
            }
            if t.can(Capability::ShieldsReadSource)
                && (self.shield_names_source(self.object_ref(slot))
                    || !t.rules_of(RuleKind::DamageSourceIsColorless).is_empty()
                        && self.ability_waits_from(slot))
            {
                // See CR 608.2h. Keep the controller and characteristics of the spell that
                // will deal the damage, even when its card changes zones again.
                self.record_source(t, slot, self.keywords(t, slot))?;
            }
            if t.can(Capability::ReadsPaid) {
                self.record_paid_card(t, slot)?;
            }
            if t.can(Capability::Hexproof) {
                self.record_target_source(t, slot)?;
            }
            if t.can_any(
                const {
                    Capabilities::any_of([
                        Capability::RecordsDamageSources,
                        Capability::DamageByControlledSource,
                        Capability::NoncombatDamageByColor,
                        Capability::CountsCreatureDealers,
                        Capability::ReadsDepartedCosts,
                        // "A creature entering ... causes a triggered ability of that creature
                        // to trigger", though it may be gone as the ability is put on the stack.
                        Capability::AbilityTriggers,
                    ])
                },
            ) || (t.can(Capability::PlayerAttachments)
                && self.object(slot).enchanted_player().is_some())
            {
                self.record_waiting_source(t, slot)?;
            }
            if t.can(Capability::CarriesEntrants) {
                self.record_carried_entrant(t, slot)?;
            }
            // "They enter as copies of the chosen creature", which has left (see CR 608.2h).
            if t.can(Capability::CopiesToEnter)
                && let Some(permanent) = self.permanent_at(slot)
                && self.replacing_about(permanent.into())
            {
                self.record_last_known(t, permanent)?;
            }
            if t.can(Capability::NotesForSource) {
                self.keep_notes(t, slot)?;
            }
            // See CR 608.2h: "If the effect requires information from a specific object,
            // including the source of the ability itself, the effect uses the current
            // information of that object if it's in the public zone it was expected to be
            // in; if it's no longer in that zone, or if the effect has moved it from a public
            // zone to a hidden zone, the effect uses the object's last known information."
            if (self.tracked(Tracker::EnteredThisTurn, slot)
                || t.can_any(
                    const {
                        Capabilities::any_of([
                            Capability::DamageTriggersReadSource,
                            Capability::ShieldsReadSource,
                            Capability::ReadsMovedPermanents,
                        ])
                    },
                ))
                && let Some(permanent) = self.permanent_at(slot)
            {
                self.record_last_known(t, permanent)?;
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

    /// A waiting ability can still ask whom its source enchanted, who controlled it, which costs were
    /// paid for its spell or whether it was a creature as it dealt damage (see CR 608.2h): "the effect uses the object’s last known
    /// information." An ability is on the stack while its costs are paid, so a source sacrificed for
    /// one is remembered too.
    #[cold]
    #[inline(never)]
    fn record_waiting_source(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        if self.permanent_at(slot).is_some() && self.ability_waits_from(slot) {
            self.record_source(t, slot, self.keywords(t, slot))?;
        }
        Ok(())
    }

    /// Keeps what a spell was before its entry leaves the stack without its resolving, for an ability
    /// of it that waits or a shield that names it as a source of damage (see CR 608.2h). Its mana
    /// value counts its X only while the entry is there (see CR 202.3e).
    #[cold]
    #[inline(never)]
    pub(crate) fn record_departing_spell(
        &mut self,
        t: &GameTable,
        spell: Spell<L>,
    ) -> Result<(), Full> {
        let object: ObjectRef<L> = spell.into();
        if self.ability_waits_from(object.slot) || self.shield_names_source(object) {
            self.record_source(t, object.slot, self.keywords(t, object.slot))?;
        }
        Ok(())
    }

    /// Keeps what the spell on top of the stack is before it starts to resolve, which takes its
    /// entry, in a game where a protection asks the mana value of a source of damage. "X is treated
    /// as the number chosen for it while the object is on the stack" (see CR 202.3e), which it is
    /// until it has resolved. A spell with no X, or an X of 0, has its card's mana value.
    #[inline]
    pub fn record_resolving_x(&mut self, t: &GameTable) -> Result<(), Full> {
        if t.can(Capability::ClassProtection)
            && t.can(Capability::ReadsSourceStats)
            && let Some(entry) = self.stack().last()
            && !entry.x.is_zero()
            && let Some(spell) = entry.spell()
        {
            self.record_source(t, spell.slot, self.keywords(t, spell.slot))?;
        }
        Ok(())
    }

    /// Whether an ability of the object in `slot` is on the stack, waits to be put there or waits for
    /// a later event.
    fn ability_waits_from(&self, slot: L::Slot) -> bool {
        let source = Some(self.object_ref(slot));
        self.stack().iter().any(|entry| entry.source() == source)
            || (self.triggers().iter()).any(|pending| pending.of.source == source)
            || (self.delayed().iter()).any(|delayed| delayed.of.source == source)
    }

    /// Remembers a departing card, in exile say, that the cost of a spell or an activated ability
    /// chose, a card about to be discarded for that cost, or a card that its own scavenge or
    /// transmute ability moves as a cost ([`vellum_card::Ability::reads_its_moved_card`]), for the spell or ability to read as it resolves (see
    /// [CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
    /// information." A permanent's row is written as it leaves the battlefield (`vellum_rules`'
    /// `look_back`).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn record_paid_card(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        let card = Some(self.object_ref(slot));
        if self.permanent_at(slot).is_none()
            && self.stack().iter().any(|entry| {
                entry.paid() == card
                    || (entry.source() == card
                        && (entry.ability_in(t))
                            .is_some_and(vellum_card::Ability::reads_its_moved_card))
            })
        {
            self.record_source(t, slot, self.keywords(t, slot))?;
        }
        Ok(())
    }

    /// Keeps what the permanent in `slot`, about to leave or phase out, was, if a "one or more
    /// permanents enter" ability waiting or on the stack carries it as one of those that entered
    /// ([`State::carry_entrants`]). "Create a token that's a copy of it" still copies a token
    /// that has left (see [CR 608.2h]): "the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn record_carried_entrant(&mut self, t: &GameTable, slot: L::Slot) -> Result<(), Full> {
        match self.permanent_at(slot) {
            Some(permanent) if self.carries_entrant(permanent.into()) => {
                self.note_entrant_leaving(permanent.into());
                self.record_last_known(t, permanent)
            }
            _ => Ok(()),
        }
    }
}
