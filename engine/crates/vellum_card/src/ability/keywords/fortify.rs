//! Fortify ([CR 702.67a]): "Fortify is an activated ability of Fortification cards. “Fortify
//! [cost]” means “[Cost]: Attach this Fortification to target land you control. Activate only as
//! a sorcery.”"
//!
//! [CR 702.67a]: https://yawgatog.com/resources/magic-rules/#R70267a

use crate::characteristics::Types;
use crate::cost::Cost;
use crate::effect::{Effect, Objects, Players};
use crate::filter::Filter;
use crate::mana::ManaCost;
use crate::target::{TargetKind, TargetSpec};

use super::{ATTACH_TO_TARGET, Ability, Behavior, Timing};

/// Fortify's target: "target land you control" (CR 702.67a).
const FORTIFY_TARGET: [TargetSpec; 1] = [TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
)];

impl Ability {
    /// Fortify ([CR 702.67a]): "“Fortify [cost]” means “[Cost]: Attach this Fortification to
    /// target land you control. Activate only as a sorcery.”" Darksteel Garrison.
    ///
    /// [CR 702.67a]: https://yawgatog.com/resources/magic-rules/#R70267a
    pub const fn fortify(mana: ManaCost) -> Ability {
        Ability::activated(Cost::mana(mana))
            .targeting(&FORTIFY_TARGET)
            .effect(&ATTACH_TO_TARGET)
            .as_a_sorcery()
    }

    /// Whether this is a fortify ability ([`Ability::fortify`]).
    pub const fn is_fortify(&self) -> bool {
        let [spec] = self.targets() else {
            return false;
        };
        matches!(self.timing, Timing::Sorcery)
            && matches!(
                self.body,
                Behavior::Data(Effect::Attach {
                    objects: Objects::This,
                    to: Objects::Target(_),
                })
            )
            && matches!(
                spec.filter,
                Filter::All([Filter::Types(land), Filter::Whose(Players::You)])
                    if land.0 == Types::LAND.0
            )
    }
}
