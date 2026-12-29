//! The keyword of an ability by which the way chooser captions it.

use vellum_engine::{GameTable, Layout, SlotId as _, State, Zone};

use super::Candidate;

/// The keyword of an ability that the way chooser captions: channel or ninjutsu, one of the
/// special actions plot, foretell, suspend and a discard
/// ([CR 116.2](https://yawgatog.com/resources/magic-rules/#R1162): "There are twelve special
/// actions"), or one of the two abilities of a permanent's reconfigure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WayKeyword {
    Channel,
    Ninjutsu,
    Plot,
    Foretell,
    Suspend,
    /// "You may discard this card any time you could cast an instant."
    Discard,
    /// Reconfigure's first ability, which attaches the Equipment.
    Attach,
    /// Reconfigure's second ability, which unattaches it.
    Unattach,
}

impl WayKeyword {
    /// The keyword of `ability`, where the chooser captions it with one.
    pub(super) fn of(ability: &vellum_card::Ability) -> Option<WayKeyword> {
        if ability.is_channel() {
            Some(WayKeyword::Channel)
        } else if ability.is_ninjutsu() {
            Some(WayKeyword::Ninjutsu)
        } else if ability.is_plot() {
            Some(WayKeyword::Plot)
        } else if ability.is_foretell() {
            Some(WayKeyword::Foretell)
        } else if ability.suspend_time().is_some() || ability.is_suspend_x() {
            Some(WayKeyword::Suspend)
        } else if ability.is_discard_as_special_action() {
            Some(WayKeyword::Discard)
        } else if ability.is_reconfigure_unattach() {
            Some(WayKeyword::Unattach)
        } else if ability.is_reconfigure() {
            Some(WayKeyword::Attach)
        } else {
            None
        }
    }

    /// A hand card can gain an action that has no paragraph on its printed face.
    pub(crate) fn granted_in_hand<L: Layout>(
        state: &State<L>,
        t: &GameTable,
        option: &Candidate,
    ) -> Option<Self> {
        let Candidate::Activate {
            slot,
            granted: true,
            ability,
            merged: None,
        } = *option
        else {
            return None;
        };
        let slot = L::Slot::from_num(slot.0)?;
        if state.object(slot).zone() != Zone::Hand {
            return None;
        }
        Self::of(state.card_grant(t, slot, ability)?.ability(t))
    }

    /// Whether the ability is a special action rather than an ability that uses the stack.
    pub fn is_special_action(self) -> bool {
        matches!(
            self,
            WayKeyword::Plot | WayKeyword::Foretell | WayKeyword::Suspend | WayKeyword::Discard
        )
    }
}
