//! "If the creature deals damage to a creature this turn, the creature dealt damage can't be
//! regenerated this turn", of the creature that a resolved ability targeted.

use super::{Governed, RuleChange, When};
use crate::Types;
use crate::effect::{Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

impl RuleChange {
    /// "If the creature deals damage to a creature this turn, the creature dealt damage can't be
    /// regenerated this turn", where the first is the ability's first target. Each creature that the
    /// target deals damage to once this effect has begun, of any player and in combat or not, can't
    /// be regenerated until the effect ends ([CR 701.19c]): such effects "cause
    /// regeneration shields to not be applied". It goes on once the target or
    /// the ability's source has left. A creature to which the target dealt damage before that is not
    /// one of them. Runesword.
    ///
    /// [CR 701.19c]: https://yawgatog.com/resources/magic-rules/#R70119c
    pub const DAMAGED_BY_TARGET_CANT_REGENERATE: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::Regenerate(Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::DEALT_DAMAGE_BY_TARGET,
            ]),
        }),
        when: When::Never,
    };
}

impl Governed {
    /// Whether it is about each creature that the ability's target deals damage to
    /// ([`RuleChange::DAMAGED_BY_TARGET_CANT_REGENERATE`]), which is marked as it is dealt the damage.
    pub const fn is_about_what_the_target_damages(&self) -> bool {
        matches!(
            self,
            Governed::Regenerate(Objects::All {
                filter: Filter::All([_, Filter::DealtDamageByMatchingThisTurn(_)]),
                ..
            })
        )
    }
}
