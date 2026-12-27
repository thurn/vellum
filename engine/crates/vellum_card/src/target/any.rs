//! Targets that may be a permanent or a player, whoever that player is.

use super::{TargetKind, TargetSpec};
use crate::characteristics::Types;
use crate::filter::Filter;

/// What "any target" may be, of the permanents (see CR 115.4).
const ANY_PERMANENT: Types = Types::CREATURE
    .union(Types::PLANESWALKER)
    .union(Types::BATTLE);

impl TargetSpec {
    /// "Any target" ([CR 115.4](https://yawgatog.com/resources/magic-rules/#R1154)): "These
    /// targets may be creatures, players, planeswalkers, or battles."
    pub const fn any_target() -> TargetSpec {
        TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Types(ANY_PERMANENT))
    }

    /// "Target permanent or player".
    pub const fn permanent_or_player() -> TargetSpec {
        TargetSpec::one(TargetKind::PermanentOrPlayer, Filter::Any)
    }

    /// "Any target that was dealt damage this turn" ([CR 115.4]): "These targets may be creatures,
    /// players, planeswalkers, or battles." A creature, planeswalker or battle that was dealt
    /// damage this turn, or a player who was. It is asked again as the spell resolves. Needle
    /// Drop.
    ///
    /// [CR 115.4]: https://yawgatog.com/resources/magic-rules/#R1154
    pub const fn any_target_dealt_damage() -> TargetSpec {
        TargetSpec::one(
            TargetKind::DamagedPermanentOrPlayer,
            Filter::All(&[Filter::Types(ANY_PERMANENT), Filter::DealtDamageThisTurn]),
        )
    }
}
