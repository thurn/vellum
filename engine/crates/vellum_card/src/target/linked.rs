//! Targets tied to an earlier target. "Another target creature that player controls" and "up to
//! one target creature that player or that planeswalker's controller controls" read who controls
//! the earlier one, "target permanent that shares a card type with it" reads its card types, and
//! "target permanent with equal or lesser mana value" reads its mana value.

use super::TargetSpec;
use crate::Quality;
use crate::characteristics::Types;
use crate::filter::Stat;

/// What a target's card types have to do with those of the object the triggered ability triggered
/// on ([`crate::Objects::TriggeredOn`]), read as that object is now or as it last was
/// ([CR 608.2h]): "the effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TypesOfThat {
    /// Nothing.
    Any,
    /// "That shares a card type with it" ([`TargetSpec::sharing_card_type_with_that`]).
    Shared,
    /// "Of the other type", of these two, as "whenever you cast an instant or sorcery spell, ...
    /// target card of the other type" ([`TargetSpec::of_the_other_type`]): the target has the one
    /// of them that the object it triggered on has not.
    OtherOf(Types),
}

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

    /// The same spec for "target [permanent] their opponents control" after "target player":
    /// only permanents that an opponent of the player chosen for the earlier spec at `spec`
    /// controls ([CR 102.3]): "In a multiplayer game between teams, a player's teammates are
    /// the other players on their team, and the player's opponents are all players not on
    /// their team." It is checked again as the ability resolves. Portal Manipulator.
    ///
    /// [CR 102.3]: https://yawgatog.com/resources/magic-rules/#R1023
    #[must_use]
    pub const fn controlled_by_opponent_of_target(self, spec: u8) -> TargetSpec {
        TargetSpec {
            controlled_by_opponent_of_target: Some(spec),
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

    /// "Another target permanent that shares one of those types with it", after a target whose
    /// filter names `types`: [`TargetSpec::sharing_card_type_with`], counting only those types,
    /// so an artifact land and a land share none of "artifact or creature" ([CR 205.2b]). Asked
    /// as targets are chosen and again as the spell resolves ([CR 608.2b]). Legerdemain.
    ///
    /// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn sharing_one_of(self, earlier: u8, types: Types) -> TargetSpec {
        TargetSpec {
            shares_among: Some(types),
            ..self.sharing_card_type_with(earlier)
        }
    }

    /// The same spec for "target [kind] other than that creature": the object the triggered
    /// ability triggered on ([`crate::Objects::TriggeredOn`]) can't be chosen while it is where
    /// it was ([CR 400.7]): "An object that moves from one zone to another becomes a new object".
    /// Pawpatch Recruit's "put a +1/+1 counter on target creature you control other than that
    /// creature". Of a creature that died it is the card it became in the graveyard, as Jackdaw
    /// Savior's "Whenever this creature or another creature you control with flying dies, return
    /// another target creature card" says.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    #[must_use]
    pub const fn other_than_that(self) -> TargetSpec {
        TargetSpec {
            other_than_that: true,
            ..self
        }
    }

    /// The same spec for "[target permanent] that shares a card type with it", where "it" is the
    /// object the triggered ability triggered on ([`crate::Objects::TriggeredOn`]): this one must
    /// have at least one of the card types that object has now, or had as it left the battlefield
    /// ([CR 608.2h]): "the effect uses the object's last known information." It is part of what makes
    /// a target legal, so it is tested again as the ability resolves, as
    /// [`TargetSpec::sharing_card_type_with`] is. Confusion in the Ranks.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[must_use]
    pub const fn sharing_card_type_with_that(self) -> TargetSpec {
        TargetSpec {
            types_of_that: TypesOfThat::Shared,
            ..self
        }
    }

    /// The same spec for "target card of the other type", of the two types in `pair` and what the
    /// triggered ability triggered on ([`TypesOfThat::OtherOf`]). It is part of what makes a target
    /// legal, so it is tested again as the ability resolves. Gale, Waterdeep Prodigy.
    #[must_use]
    pub const fn of_the_other_type(self, pair: Types) -> TargetSpec {
        TargetSpec {
            types_of_that: TypesOfThat::OtherOf(pair),
            ..self
        }
    }

    /// The same spec for "[target permanent] with equal or lesser mana value" after an earlier
    /// target permanent: this one's mana value must be at most the mana value that the permanent
    /// chosen for the earlier spec at `earlier` has now. A permanent with no mana cost has mana
    /// value 0 ([CR 202.3a]): "The mana value of an object with no mana cost is 0, unless that
    /// object is the back face of a nonmodal double-faced permanent or spell, or it is a melded
    /// permanent."
    ///
    /// It is part of what makes a target legal, so it is tested as targets are chosen
    /// ([CR 601.2c]) and again as the ability resolves ([CR 608.2b]), as
    /// [`TargetSpec::sharing_card_type_with`] is. The earlier spec is offered only permanents that
    /// leave this one a choice, and the two are different permanents
    /// ([`TargetSpec::distinct`]). Puca's Mischief.
    ///
    /// [CR 202.3a]: https://yawgatog.com/resources/magic-rules/#R2023a
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn with_mana_value_at_most_target(self, earlier: u8) -> TargetSpec {
        TargetSpec {
            at_most_target: Some((Stat::ManaValue, earlier)),
            distinct: true,
            ..self
        }
    }

    /// The same spec for "[target creature] with power less than or equal to that creature's
    /// power" after an earlier target creature, as
    /// [`TargetSpec::with_mana_value_at_most_target`] does of mana values: this one's power must
    /// be at most the power that the creature chosen for the spec at `earlier` has now. Both are
    /// tested as targets are chosen (see CR 601.2c) and again on resolution (see CR 608.2b).
    /// Spawnbroker.
    #[must_use]
    pub const fn with_power_at_most_target(self, earlier: u8) -> TargetSpec {
        TargetSpec {
            at_most_target: Some((Stat::Power, earlier)),
            distinct: true,
            ..self
        }
    }

    /// The same spec for "[target creature] that target Wall blocked this turn", where the Wall is
    /// the earlier target of the spec at `earlier`: only creatures which that one blocked at some
    /// time this turn, in this combat or an earlier one, whether or not either is still in combat.
    /// A creature that blocked the Wall is none of them. The earlier spec is offered only
    /// permanents that blocked something this one may choose ([CR 601.2c]). Once chosen, the
    /// creature stays legal if the Wall leaves, because what the Wall blocked doesn't change (see
    /// [CR 608.2b]). Glyph of Delusion.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn blocked_this_turn_by_target(self, earlier: u8) -> TargetSpec {
        TargetSpec {
            blocked_this_turn_by_target: Some(earlier),
            ..self
        }
    }

    /// The same spec for "that share a creature type": every target chosen for it has one
    /// value of `quality` in common, as Secret Tunnel's "two target creatures you control that
    /// share a creature type". Each target after the first is chosen among those that share
    /// one with the targets before it (see [CR 601.2c]): "The player announces their choice of
    /// an appropriate object or player for each target the spell requires." It is asked again
    /// as the ability resolves (see [CR 608.2b]): "Other changes to the game state may cause a
    /// target to no longer be legal; for example, its characteristics may have changed". A
    /// target that has left the battlefield is compared as it last existed there. The load
    /// check says which qualities and counts it takes.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn sharing(self, quality: Quality) -> TargetSpec {
        TargetSpec {
            sharing: Some(quality),
            ..self
        }
    }

    /// The same spec for "with equal toughness": all targets must share this value as chosen
    /// ([CR 601.2c]): "The player announces their choice of an appropriate object or player for
    /// each target the spell requires", and as the spell or ability resolves ([CR 608.2b]):
    /// V.A.T.S.'s ruling, "In the rare case where the legal targets no longer all have equal
    /// toughness ... when V.A.T.S. tries to resolve, it won't resolve." One target alone has
    /// nothing to differ from. The load check takes any number of permanents.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn same_value(self, stat: Stat) -> TargetSpec {
        assert!(!stat.is_of_a_filter_alone(), "no reader compares it");
        TargetSpec {
            same_value: Some(stat),
            ..self
        }
    }

    /// Require a shared creature type within this target group.
    #[must_use]
    pub const fn sharing_creature_type(self) -> TargetSpec {
        self.sharing(Quality::CreatureType)
    }

    /// The same spec for "that share no creature types": its two targets have no creature type in
    /// common, the opposite of [`TargetSpec::sharing`] a creature type. A creature with no
    /// creature type shares none with any. The first target is offered only while another can go
    /// with it, and the second only if it goes with the first ([CR 601.2c]): "The player announces
    /// their choice of an appropriate object or player for each target the spell requires." If the
    /// two share a type as the spell resolves, both are illegal (see CR 608.2b), and a target that
    /// has left is compared as it last existed. The load check takes exactly two permanents.
    /// Rivals' Duel.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[must_use]
    pub const fn sharing_no_creature_type(self) -> TargetSpec {
        TargetSpec {
            no_shared_type: true,
            ..self
        }
    }

    /// This spec with each earlier spec it names counted `start` later. A mode's specs name each
    /// other by their place in the mode, and the targets of a modal spell are one list in the
    /// order of the chosen modes, so `start` is the number of specs before the mode's own.
    #[must_use]
    pub const fn counted_from(mut self, start: u8) -> TargetSpec {
        const fn later(earlier: &mut Option<u8>, start: u8) {
            if let Some(spec) = earlier {
                *spec += start;
            }
        }
        later(&mut self.owned_by_target, start);
        later(&mut self.owned_by_controller_of_target, start);
        later(&mut self.attached_to_target, start);
        later(&mut self.controlled_by_target, start);
        later(&mut self.controlled_by_opponent_of_target, start);
        later(&mut self.shares_card_type_with, start);
        later(&mut self.blocked_this_turn_by_target, start);
        if let Some((_, spec)) = &mut self.at_most_target {
            *spec += start;
        }
        self
    }

    /// The earlier spec whose target says which permanents this one may choose, by who controls
    /// them ([`TargetSpec::controlled_by_target`]), by their card types
    /// ([`TargetSpec::sharing_card_type_with`]), by their mana value
    /// ([`TargetSpec::with_mana_value_at_most_target`]) or by whether it blocked them
    /// ([`TargetSpec::blocked_this_turn_by_target`]). The load check lets a spec have only one
    /// of the four, or of [`TargetSpec::owned_by_controller_of_target`].
    pub const fn follows(&self) -> Option<u8> {
        if self.controlled_by_target.is_some() {
            self.controlled_by_target
        } else if self.shares_card_type_with.is_some() {
            self.shares_card_type_with
        } else if let Some((_, earlier)) = self.at_most_target {
            Some(earlier)
        } else if self.owned_by_controller_of_target.is_some() {
            self.owned_by_controller_of_target
        } else {
            self.blocked_this_turn_by_target
        }
    }
}
