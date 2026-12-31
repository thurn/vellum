//! Targets that a player other than the ability's controller chooses.

use super::TargetSpec;
use crate::{Amount, Condition, Filter, Players, Types};

/// What an opponent who chooses a target "of an opponent's choice" may choose among.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpponentsChoice {
    /// Only the permanents that opponent controls: "... they control".
    TheyControl,
    /// Whatever the spec's kind and filter allow: "any target of an opponent's choice".
    Any,
    /// Whatever the spec's kind and filter allow, chosen by the player who controls the
    /// permanent chosen for the ability's first target: "that opponent chooses target creature".
    ControllerOfFirst,
}

/// Which player other than its controller chooses a triggered ability's target, and what they may
/// choose among.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarriedChoice {
    /// The player the ability carries, among what that player's opponents control: "one of their
    /// opponents controls".
    OpponentsControl,
    /// The player the ability carries, among what that player controls or has in their graveyard:
    /// "they control".
    TheyControl,
    /// The controller of the object the ability triggered on, among whatever the spec's kind and
    /// filter allow: "target creature of their choice".
    ItsController,
    /// The player carried by the trigger chooses within the original controller's filter: "of that
    /// player's choice".
    CarriedPlayer,
    /// The attacking player, among whatever the spec's kind and filter allow: "target permanent of
    /// their choice".
    AttackingPlayer,
    /// The player the ability carries chooses, among their opponents who control more
    /// permanents of these types than they do.
    OpponentsControllingMore(Types),
    /// The player the ability carries chooses, among their opponents for whom the amount is
    /// greater than it is for them.
    OpponentsWithMore(&'static Amount),
    /// As [`CarriedChoice::OpponentsWithMore`], for the opponents for whom the amount is less
    /// than it is for them.
    OpponentsWithFewer(&'static Amount),
}

impl TargetSpec {
    /// "You choose target creature an opponent controls, and that opponent chooses target
    /// creature": the second target, chosen by the controller of the first one as the ability is
    /// put on the stack ([CR 601.2c], [CR 602.2b]). The first spec is the ability's controller's.
    /// The ability stays its controller's, so hexproof and protection are read for them, and both
    /// specs may choose the same creature, since each is its own use of the word "target"
    /// ([CR 115.3]). Mogg Assassin.
    ///
    /// [CR 115.3]: https://yawgatog.com/resources/magic-rules/#R1153
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    #[must_use]
    pub const fn chosen_by_controller_of_first() -> TargetSpec {
        TargetSpec {
            chosen_by_opponent: Some(OpponentsChoice::ControllerOfFirst),
            ..TargetSpec::creature()
        }
    }

    /// "Target opponent who has ... as you activate this ability": a player is a legal target
    /// only if `condition` holds as targets are chosen ([CR 601.2c], [CR 602.2b]), read with
    /// the ability's controller as "you" and the player as "that player". It is not asked again
    /// as the ability resolves. Keeper of the Dead.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    #[must_use]
    pub const fn only_as_chosen(self, condition: &'static Condition) -> TargetSpec {
        TargetSpec {
            only_as_chosen: Some(condition),
            ..self
        }
    }

    /// "[That player] chooses target player who has more [of something] than they do and is
    /// their opponent": as [`TargetSpec::their_opponent_controlling_more`], but comparing
    /// `amount`, read with each of the two players as "you". Asked again as the ability resolves
    /// ([CR 608.2b]). Oath of Lieges, Oath of Scholars.
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn opponent_of_carried_with_more(amount: &'static Amount) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::OpponentsWithMore(amount)),
            ..TargetSpec::player()
        }
    }

    /// "[That player] chooses target player whose graveyard has fewer creature cards in it than
    /// their graveyard does and is their opponent": as
    /// [`TargetSpec::opponent_of_carried_with_more`], for the opponents with less of `amount`.
    /// Oath of Ghouls.
    #[must_use]
    pub const fn opponent_of_carried_with_fewer(amount: &'static Amount) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::OpponentsWithFewer(amount)),
            ..TargetSpec::player()
        }
    }

    /// "[Permanent] of an opponent's choice": the caster picks an opponent as they cast the spell,
    /// and that opponent picks the target among the permanents `filter` accepts, read from the
    /// caster's side (see CR 601.2c). Volcanic Offering.
    #[must_use]
    pub const fn permanent_of_opponents_choice(filter: Filter) -> TargetSpec {
        TargetSpec {
            chosen_by_opponent: Some(OpponentsChoice::Any),
            ..TargetSpec::permanent(filter)
        }
    }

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
            chosen_by_carried: Some(CarriedChoice::OpponentsControl),
            ..TargetSpec::creature()
        }
    }

    /// "[That player] chooses target player who controls more [types] than they do and is their
    /// opponent": the player the triggered ability carries chooses, and both "their opponent" and
    /// "more than they do" are about that player ([CR 115.1]). The controller of the ability stays
    /// its controller, so hexproof is read for them. Asked again as the ability resolves
    /// ([CR 608.2b]). Oath of Druids.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn their_opponent_controlling_more(types: Types) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::OpponentsControllingMore(types)),
            ..TargetSpec::player()
        }
    }

    /// "[That player] chooses target [permanent] another player controls": the player the triggered
    /// ability carries chooses the target, among the permanents of their opponents matching this
    /// spec's filter, as [`TargetSpec::creature_chosen_by_that_player`] says of creatures.
    /// Confusion in the Ranks.
    #[must_use]
    pub const fn others_chosen_by_that_player(self) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::OpponentsControl),
            ..self
        }
    }

    /// "[That player] chooses target [permanent] they control": the player the triggered ability
    /// carries chooses the target, among the permanents they control matching this spec's filter
    /// ([CR 115.1]). The controller of the ability stays its controller, so hexproof and
    /// protection are read for them. Only a triggered ability carries a player. Magus of the Abyss.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn chosen_by_that_player(self) -> TargetSpec {
        TargetSpec {
            whose_carried: true,
            chosen_by_carried: Some(CarriedChoice::TheyControl),
            ..self
        }
    }

    /// The player carried by the trigger chooses within the original controller's filter
    /// ([CR 115.1], [CR 603.3d]): "destroy target nonland permanent of that player's choice that
    /// one of your opponents controls." Unlike [`TargetSpec::chosen_by_that_player`], this does
    /// not require the chooser to control the target. The controller of the ability stays its
    /// controller, so hexproof, protection, and relative filters such as "one of your opponents
    /// controls" are read for them. Only a triggered ability carries a player. Bladegriff
    /// Prototype.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    /// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
    #[must_use]
    pub const fn chosen_by_carried_player(self) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::CarriedPlayer),
            ..self
        }
    }

    /// "That creature's controller may have target creature of their choice ...": the controller of
    /// the object the ability triggered on chooses the target, whoever controls it, as the ability
    /// is put on the stack ([CR 115.1]): "Some spells and abilities require their controller to
    /// choose one or more targets for them." The text here names another player. The controller of
    /// the ability stays its controller, so hexproof and protection are read for them. Death Match.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn of_its_controllers_choice(self) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::ItsController),
            ..self
        }
    }

    /// "That attacking player may tap or untap target permanent of their choice": the active player,
    /// who alone declares attackers (see CR 508.1), chooses the target as the ability is put on the
    /// stack ([CR 603.3d]), whoever controls it. The controller of the ability stays its controller,
    /// so a creature of theirs with hexproof is a legal target. Only an ability that triggers as
    /// attackers are declared says it. Unlike [`TargetSpec::chosen_by_carried_player`], it names the
    /// attacking player where the player the trigger carries is the one attacked. Curse of Inertia.
    ///
    /// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
    #[must_use]
    pub const fn of_attacking_players_choice(self) -> TargetSpec {
        TargetSpec {
            chosen_by_carried: Some(CarriedChoice::AttackingPlayer),
            ..self
        }
    }

    /// "[Target creatures] that player controls", in a mode that an opponent chose
    /// ([`crate::Ability::opponent_chooses_mode`]): only permanents that opponent
    /// ([`crate::Players::ModeChooser`]) controls. The mode is chosen before the targets
    /// ([CR 601.2c]), and who controls them is asked again as the spell resolves ([CR 608.2b]): "If
    /// the spell or ability specifies targets, it checks whether the targets are still legal." Only
    /// an "up to" spec says it, so that the mode can be chosen whoever is asked. Fatal Lore.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    #[must_use]
    pub const fn controlled_by_mode_chooser(self) -> TargetSpec {
        TargetSpec {
            controlled_by_mode_chooser: true,
            ..self
        }
    }

    /// "Target creature of an opponent's choice they control": as the spell is cast, its
    /// controller chooses an opponent and that player chooses the target, among the creatures
    /// they control ([CR 115.1]). The spell stays its controller's, so hexproof and protection
    /// are read for them. Evangelize.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn creature_of_opponents_choice_they_control() -> TargetSpec {
        TargetSpec {
            chosen_by_opponent: Some(OpponentsChoice::TheyControl),
            ..TargetSpec::creature()
        }
    }

    /// "Target creature of an opponent's choice": an opponent chosen by the activator picks any
    /// legal creature for this target, whoever controls it ([CR 115.1]): "Some spells and
    /// abilities require their controller to choose one or more targets for them." The text here
    /// names another player. The ability stays its controller's, so hexproof and protection are
    /// read for them. Diaochan, Artful Beauty.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn creature_of_opponents_choice() -> TargetSpec {
        TargetSpec {
            chosen_by_opponent: Some(OpponentsChoice::Any),
            ..TargetSpec::creature()
        }
    }

    /// "Any target of an opponent's choice": as the ability is put on the stack, its controller
    /// chooses an opponent and that player chooses the target ([CR 603.3d]), which may be any
    /// target, their own side included. The ability stays its controller's, so hexproof and
    /// protection are read for them. Karplusan Minotaur.
    ///
    /// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
    #[must_use]
    pub const fn any_target_of_opponents_choice() -> TargetSpec {
        TargetSpec {
            chosen_by_opponent: Some(OpponentsChoice::Any),
            ..TargetSpec::any_target()
        }
    }

    /// "Target creature card of an opponent's choice from your graveyard": a creature card in the
    /// graveyard of the ability's controller, chosen as
    /// [`TargetSpec::any_target_of_opponents_choice`] is. It is a target of the ability
    /// ([CR 115.1]). Mausoleum Turnkey.
    ///
    /// [CR 115.1]: https://yawgatog.com/resources/magic-rules/#R1151
    #[must_use]
    pub const fn creature_card_of_opponents_choice_in_your_graveyard() -> TargetSpec {
        TargetSpec {
            chosen_by_opponent: Some(OpponentsChoice::Any),
            ..TargetSpec::graveyard_card(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))
        }
    }
}
