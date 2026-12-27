//! Targets tied to an earlier target. "Another target creature that player controls" and "up to
//! one target creature that player or that planeswalker's controller controls" read who controls
//! the earlier one, and "target permanent that shares a card type with it" reads its card types.

use super::TargetSpec;

impl TargetSpec {
    /// The same spec for "another target creature that player controls" after "target creature
    /// an opponent controls": only permanents the controller of the object chosen for the
    /// earlier spec at `spec` controls. It is part of what makes a target legal, so it is tested
    /// as targets are chosen ([CR 601.2c]): "The player announces their choice of an appropriate
    /// object or player for each target the spell requires", and again as the spell resolves
    /// ([CR 115.1]): "The targets are object(s) and/or player(s) the spell or ability will
    /// affect." The spec is also [`TargetSpec::distinct`], and the earlier one is offered only
    /// permanents that leave it a choice. Breaking of the Fellowship.
    ///
    /// The earlier spec may instead be one target player ("target land that player controls"
    /// after "target opponent"): only players who leave the permanent a choice are offered.
    /// The Fall of Kroog.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn controlled_by_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            controlled_by_target: Some(spec),
            distinct: true,
            ..self
        }
    }

    /// The same spec for "[target] that player or that planeswalker's controller controls" after
    /// "target player or planeswalker": only permanents controlled by the player chosen for the
    /// earlier spec at `spec`, or by the controller of the permanent chosen for it. Unlike
    /// [`TargetSpec::controlled_by_target`], which says "another target", the earlier target may be
    /// chosen again ([CR 115.3]): "If the spell or ability uses the word “target” in multiple
    /// places, the same object or player can be chosen once for each instance of the word
    /// “target” (as long as it fits the targeting criteria)." So a planeswalker that is also a
    /// creature may be both. With an optional spec ([`TargetSpec::up_to_one`]) the earlier target
    /// may be one that leaves it no choice (Chandra, Pyromaster and Soul of Shandalar). With a
    /// required one, only players who leave it a choice are offered, and their planeswalkers
    /// (Searing Blaze).
    ///
    /// [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
    #[must_use]
    pub const fn controlled_with_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            controlled_by_target: Some(spec),
            ..self
        }
    }

    /// The same spec for "[target permanent] that shares a card type with it" after an earlier
    /// target permanent: this one must have at least one of the card types that the permanent
    /// chosen for the earlier spec at `earlier` has now ([CR 205.2b]): "Such objects satisfy the
    /// criteria for any effect that applies to any of their card types." Supertypes and subtypes
    /// are no card types.
    ///
    /// It is part of what makes a target legal, so it is tested as targets are chosen
    /// ([CR 601.2c]): "The player announces their choice of an appropriate object or player for
    /// each target the spell requires", and again as the ability resolves ([CR 608.2b]): "Other
    /// changes to the game state may cause a target to no longer be legal; for example, its
    /// characteristics may have changed". The earlier spec is offered only permanents that leave
    /// this one a choice. The two are different permanents, so the spec is also
    /// [`TargetSpec::distinct`]. Daring Thief.
    ///
    /// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn sharing_card_type_with(self, earlier: u8) -> TargetSpec {
        TargetSpec {
            shares_card_type_with: Some(earlier),
            distinct: true,
            ..self
        }
    }

    /// The earlier spec whose target says which permanents this one may choose, by who controls
    /// them ([`TargetSpec::controlled_by_target`]) or by their card types
    /// ([`TargetSpec::sharing_card_type_with`]). The load check lets a spec have only one of the
    /// two.
    pub const fn follows(&self) -> Option<u8> {
        match self.controlled_by_target {
            Some(of) => Some(of),
            None => self.shares_card_type_with,
        }
    }
}
