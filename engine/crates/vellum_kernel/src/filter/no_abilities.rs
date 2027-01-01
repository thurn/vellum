//! Whether an object has no abilities ([`Filter::NoAbilities`](vellum_card::Filter::NoAbilities)).
//!
//! Implements: CR 113.12
//!
//! [CR 113.12](https://yawgatog.com/resources/magic-rules/#R11312): "An effect that sets an
//! object's characteristic, or simply states a quality of that object, is different from an
//! ability granted by an effect. When an object "gains" or "has" an ability, that ability can be
//! removed by another effect. If an effect defines a characteristic of the object, or states a
//! quality of that object, it's not granting an ability." So a creature that an effect turned red
//! or says can't be blocked still has no abilities.

use vellum_card::{Face, Keywords, Words, Zone};

use crate::layout::Layout;
use crate::object::{AbilityMask, Derived};
use crate::protection::Protections;
use crate::query::zone_characteristics::SoFar;
use crate::reference::Graveyard;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Whether `face` prints an ability that is neither a keyword of [`Keywords`] nor in
/// [`Face::abilities`]: a way to cast it, an additional cost, or when it may be cast.
pub fn prints_casting_ability(face: &Face) -> bool {
    !face.casting.is_empty()
        || !face.additional_cost.is_empty()
        || face.cast_condition.is_some()
        || face.flash_if.is_some()
}

/// Whether `face` prints no ability. A basic land type gives an intrinsic mana ability (see
/// CR 305.6).
pub fn prints_none(face: &Face) -> bool {
    face.keywords.is_empty()
        && face.abilities.is_empty()
        && !prints_casting_ability(face)
        && crate::table::land_mana(face, &Words::NONE) == 0
}

impl<L: Layout> State<L> {
    /// Whether the object in `slot` has no abilities now: a permanent after the layers, and a
    /// card elsewhere with what effects give it there.
    #[cold]
    #[inline(never)]
    pub(crate) fn has_no_abilities(&self, t: &GameTable, slot: L::Slot) -> bool {
        if self.object(slot).on_battlefield() {
            self.row_has_no_abilities(t, slot, self.derived(slot))
        } else {
            self.keywords(t, slot).is_empty() && self.card_has_no_other_abilities(t, slot)
        }
    }

    /// Whether the permanent in `slot` has no abilities by the layer results `d`, which a run of
    /// the layers may still be making: it asks after layer 6 has given and taken every ability
    /// (see [CR 613.1f](https://yawgatog.com/resources/magic-rules/#R6131f)).
    #[cold]
    #[inline(never)]
    pub fn row_has_no_abilities(&self, t: &GameTable, slot: L::Slot, d: &Derived<L>) -> bool {
        let face = self.definition(slot).face(t);
        let lost = d.lost;
        let every_lost = lost == L::AbilityMask::ALL;
        let beyond_mana_lost = lost.beyond_mana();
        // "This creature can't block" is an ability where the card prints it, and only a
        // quality where an effect states it (see CR 113.12).
        let stated = if face.keywords.contains(Keywords::CANT_BLOCK) && !beyond_mana_lost {
            Keywords::NONE
        } else {
            Keywords::CANT_BLOCK
        };
        let granted = d.granted;
        let (keywords, protection) = (d.keywords, d.protection);
        if !keywords.minus(stated).is_empty()
            || protection != Protections::NONE
            || self.gives_any(granted)
        {
            return false;
        }
        if every_lost {
            return true;
        }
        // An exchange takes the way to cast the card away with the rest of its text.
        let casting = self.exchanged_text(slot).is_none() && prints_casting_ability(face);
        let kept = (0u8..)
            .zip(face.abilities)
            .any(|(n, _)| !lost.contains(vellum_card::AbilityIx::new(n)));
        !kept
            && (beyond_mana_lost || !casting)
            && self.definition(slot).facts(t).land_mana == 0
            && !self.text_values(slot).merged_faces(t).any(|(card, face)| {
                !beyond_mana_lost
                    || (t.def(card).face(face).abilities.iter()).any(super::is_mana_ability)
            })
    }

    /// Whether the card in `slot`, outside the battlefield, has no ability besides the keywords
    /// of [`Keywords`]: none its text prints, and none an effect gives it.
    fn card_has_no_other_abilities(&self, t: &GameTable, slot: L::Slot) -> bool {
        let lost = self.lost_abilities_in_graveyard(t, slot);
        self.abilities(t, slot).next().is_none()
            && self.card_grant(t, slot, 0).is_none()
            && (lost || self.intrinsic_mana(t, slot) == 0)
            && (lost || !prints_casting_ability(self.definition(slot).face(t)))
            && !self.is_given_warp(t, slot)
            && !self.is_given_madness(t, slot)
            && !self.gains_casting(t, slot)
            && !(t.can(Capability::Miracle)
                && self.object(slot).zone() == Zone::Hand
                && self.miracles_given(t, slot).next().is_some())
    }

    /// Whether an effect gives the card in `slot` a way to cast it from its graveyard: escape,
    /// retrace, mayhem or flashback.
    fn gains_casting(&self, t: &GameTable, slot: L::Slot) -> bool {
        let Some(card) = self.card_in(self.object_ref(slot), Graveyard) else {
            return false;
        };
        self.escape_from(t, card).is_some()
            || self.retrace_from(t, card).is_some()
            || self.jump_start_from(t, card).is_some()
            || self.has_resolved_jump_start(t, card.slot())
            || self.resolved_escapes(t, card.slot()) != 0
            || self.beam_me_up_from(t, card.slot()).is_some()
            || self.mayhem_from(t, card).is_some()
            || self.flashback_from(t, card, &|_| true).is_some()
    }

    /// [`State::has_no_abilities`] of a card or spell whose characteristics are being worked out
    /// zone by zone, with the keywords `so_far` has.
    #[cold]
    #[inline(never)]
    pub(super) fn has_no_abilities_so_far(
        &self,
        t: &GameTable,
        slot: L::Slot,
        so_far: &SoFar,
    ) -> bool {
        let lost = self.lost_abilities_in_graveyard(t, slot);
        so_far.keywords.is_empty()
            && self.abilities(t, slot).next().is_none()
            && self.card_grant(t, slot, 0).is_none()
            && (lost || {
                let face = self.definition(slot).face(t);
                !prints_casting_ability(face) && self.definition(slot).facts(t).land_mana == 0
            })
    }
}
