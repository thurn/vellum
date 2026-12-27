//! Targets that a player other than the ability's controller chooses.

use super::TargetSpec;

impl TargetSpec {
    /// "[That player] chooses target creature one of their opponents controls": the player the
    /// triggered ability carries chooses the target, among the creatures their opponents control
    /// ([CR 115.1]): "Some spells and abilities require their controller to choose one or more
    /// targets for them." The text here names another player. The controller of the ability stays
    /// its controller, so hexproof and protection are read for them. Only a triggered ability
    /// carries a player. Necrotic Plague.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn creature_chosen_by_that_player() -> TargetSpec {
        TargetSpec {
            chosen_by_carried: true,
            ..TargetSpec::creature()
        }
    }
}
