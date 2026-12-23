//! Which cards have warp, and which cards in exile are warped.
//!
//! Implements: CR 702.185b
//!
//! [CR 702.185b](https://yawgatog.com/resources/magic-rules/#R702185b): "Some effects refer to
//! “warped” cards in exile. A warped card in exile is one that was exiled by the delayed
//! triggered ability created by a warp ability." That ability starts the permission to cast the
//! card, which is about the object the card became in exile and ends as it leaves, so the
//! permission is what the state keeps of it ([`PermitStatus::Warped`]).

use vellum_card::{CastingOption, Governed, PermitStatus, Words, Zone};

use super::Evaluate as _;
use crate::layout::Layout;
use crate::rule_changes::RuleKind;
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Whether the card in `slot` is a warped card in exile.
    #[cold]
    #[inline(never)]
    pub fn is_warped(&self, slot: L::Slot) -> bool {
        let card = self.object_ref(slot);
        self.object(slot).zone() == Zone::Exile
            && self
                .cast_permissions()
                .any(|p| p.card == card && p.terms.status == PermitStatus::Warped)
    }

    /// Whether the object in `slot` has warp: its face prints it (a face-down object has no
    /// text), or it is a card in a hand to which a rule change gives it.
    #[cold]
    #[inline(never)]
    pub fn has_warp(&self, t: &GameTable, slot: L::Slot) -> bool {
        if self.object(slot).face().is_face_down() {
            return false;
        }
        let printed = self.copiable(slot).face(t).casting;
        printed
            .iter()
            .any(|option| matches!(option, CastingOption::Warp { .. }))
            || self.is_given_warp(t, slot)
    }

    /// Whether a rule change in force gives warp to the card in `slot`, in its owner's hand
    /// ([`Governed::GrantWarp`]). The filter reads the card as it is in the hand.
    pub fn is_given_warp(&self, t: &GameTable, slot: L::Slot) -> bool {
        if self.object(slot).zone() != Zone::Hand {
            return false;
        }
        let Some(owner) = self.object(slot).owner() else {
            return false;
        };
        let in_force = self
            .rules_for(owner)
            .common(t.rules_of(RuleKind::KeyedCost));
        in_force.iter().any(|id| {
            matches!(t.rule(id).what, Governed::GrantWarp { cards, .. }
                if cards.matches(self, t, slot, owner, &Words::NONE))
        })
    }
}
