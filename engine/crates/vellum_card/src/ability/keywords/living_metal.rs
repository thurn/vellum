//! Living metal (CR 702.161).

use super::Ability;
use crate::characteristics::Types;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::{Condition, Objects, Players};

/// What living metal makes its permanent, beside its other types.
const ARTIFACT_CREATURE: &[Modification] = &[Modification::AddTypes(
    Types::ARTIFACT.union(Types::CREATURE),
)];

impl Ability {
    /// Living metal ([CR 702.161a]): "'Living metal' means 'During your turn, this permanent is an
    /// artifact creature in addition to its other types.'" The Vehicle has its printed power and
    /// toughness while it is a creature. Goldbug, Scrappy Scout.
    ///
    /// [CR 702.161a]: https://yawgatog.com/resources/magic-rules/#R702161a
    pub const fn living_metal() -> Ability {
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: ARTIFACT_CREATURE,
        })
    }

    /// Whether this is living metal ([`Ability::living_metal`]).
    pub fn is_living_metal(&self) -> bool {
        self.layer().is_some_and(|layer| {
            matches!(layer.affected, Objects::This)
                && matches!(layer.condition, Some(Condition::TurnOf(Players::You)))
                && matches!(
                    layer.modifications,
                    [Modification::AddTypes(types)]
                        if *types == Types::ARTIFACT.union(Types::CREATURE)
                )
        })
    }
}
