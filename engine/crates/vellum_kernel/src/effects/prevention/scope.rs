//! Which damage a prevention shield is about, by its recipient, its source and whether it is combat
//! damage.
//!
//! Implements: none. The parent module declares the rules of shields.

use vellum_card::PreventSide;

use super::{Shield, ShieldFilter, ShieldLimit};
use crate::layout::Layout;

/// Which side of a damage event a shield matches and whether it requires combat damage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ShieldScope {
    To,
    By,
    ToAndBy,
    CombatTo,
    CombatBy,
    CombatToAndBy,
    /// Damage by the permanent it is on to a player.
    ByToPlayers,
    CombatByToPlayers,
    /// Damage to the player it is on and to the permanents that player controls as it would be
    /// dealt, which share the one shield: "Prevent the next X damage that would be dealt to you
    /// and/or permanents you control this turn."
    ToYours,
    /// Damage to any player or permanent, which share the one shield: "The next time a red source of
    /// your choice would deal damage this turn, prevent that damage." Its filter says which sources it
    /// is against. It is kept for the player who made it, and lasts though that player leaves the game.
    ToAnything,
}

impl ShieldScope {
    /// The scope of an instruction about `side` of the damage.
    pub const fn new(side: PreventSide, combat_only: bool) -> Self {
        match (side, combat_only) {
            (PreventSide::To, false) => Self::To,
            (PreventSide::By, false) => Self::By,
            (PreventSide::ToAndBy, false) => Self::ToAndBy,
            (PreventSide::To, true) => Self::CombatTo,
            (PreventSide::By, true) => Self::CombatBy,
            (PreventSide::ToAndBy, true) => Self::CombatToAndBy,
            (PreventSide::ByToPlayers, false) => Self::ByToPlayers,
            (PreventSide::ByToPlayers, true) => Self::CombatByToPlayers,
        }
    }

    /// Whether it is only about damage dealt to players.
    pub const fn is_to_players(self) -> bool {
        matches!(self, Self::ByToPlayers | Self::CombatByToPlayers)
    }

    /// Whether it matches damage on whose recipient side (`to`) and source side (`by`) the
    /// shield is. Whether that recipient is a player is asked apart
    /// ([`ShieldScope::is_to_players`]).
    pub fn matches(self, to: bool, by: bool, combat: bool) -> bool {
        match self {
            Self::ToAnything => true,
            Self::To | Self::ToYours => to,
            Self::By | Self::ByToPlayers => by,
            Self::ToAndBy => to || by,
            Self::CombatTo => combat && to,
            Self::CombatBy | Self::CombatByToPlayers => combat && by,
            Self::CombatToAndBy => combat && (to || by),
        }
    }

    /// Whether a shield for the next time is about what deals the damage, or is shared by all it is
    /// dealt to ([`ShieldScope::ToYours`]), and not about one recipient: all that the source deals at
    /// that time is prevented, to however many recipients. "The next time that creature would deal combat damage" (see CR 510.2, CR 615.8).
    pub const fn spans_recipients(self) -> bool {
        match self {
            Self::By
            | Self::CombatBy
            | Self::ByToPlayers
            | Self::CombatByToPlayers
            | Self::ToYours
            | Self::ToAnything => true,
            Self::To | Self::CombatTo | Self::ToAndBy | Self::CombatToAndBy => false,
        }
    }
}

impl<L: Layout> Shield<L> {
    /// Whether a shield kept on a player is about damage to or by others and not about protecting
    /// that player alone, so it lasts until it expires even if that player leaves the game (see
    /// CR 800.4a).
    pub fn outlasts_controller(self) -> bool {
        self.filter.is_of_a_group()
            || self.scope == ShieldScope::ToAnything
            || (matches!(self.filter, ShieldFilter::Linked(_))
                && matches!(self.scope, ShieldScope::By | ShieldScope::CombatBy))
    }

    /// Whether it prevents the next damage that any one of several sources would deal: "The next time
    /// a creature of the chosen type would deal damage to you". One token of a stack is one of them.
    pub const fn is_for_next_of_several(self) -> bool {
        matches!(self.limit, ShieldLimit::NextTime)
            && matches!(
                self.filter,
                ShieldFilter::OfCreatureType(_) | ShieldFilter::Sources(_)
            )
    }
}
