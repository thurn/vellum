//! Targets that a player other than the ability's controller chooses.

use super::TargetSpec;
use crate::{Filter, Players, Types};

/// What an opponent who chooses a target "of an opponent's choice" may choose among.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum OpponentsChoice {
    /// Only the permanents that opponent controls: "... they control".
    TheyControl,
    /// Whatever the spec's kind and filter allow: "any target of an opponent's choice".
    Any,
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
}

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
