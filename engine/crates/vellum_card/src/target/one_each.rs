//! "For each player, choose target permanent that player controls": the grouping of
//! [`TargetSpec::for_each_player`] with one target required of each player's, and of
//! [`TargetSpec::for_each_opponent`] with one required of each opponent who has one.

use super::{PerPlayer, TargetSpec};

impl TargetSpec {
    /// Choose exactly one legal permanent controlled by each player: "for each player, choose
    /// target permanent that player controls". The one player who puts the ability on the stack
    /// chooses them all, their own among them, and an ability that finds no target for some
    /// player can't be put there ([CR 603.3d]): "If a choice is required when the triggered
    /// ability goes on the stack but no legal choices can be made for it, ... the ability is
    /// simply removed from the stack." `count` is 1 and stands for one each: the number of
    /// targets is the number of players. Vaevictis Asmadi, the Dire.
    ///
    /// [CR 603.3d]: https://yawgatog.com/resources/magic-rules/#R6033d
    #[must_use]
    pub const fn one_for_each_player(self) -> TargetSpec {
        TargetSpec {
            count: 1,
            optional: false,
            minimum: 0,
            per: PerPlayer::All,
            ..self
        }
    }

    /// Choose exactly one legal permanent controlled by each opponent who has one: "for each
    /// opponent, destroy target noncreature permanent that player controls". An opponent with
    /// nothing legal is passed over, and the ability stays on the stack: "If an opponent has any
    /// legal permanents to target, you must target one of them." Sylvan Primordial.
    #[must_use]
    pub const fn one_for_each_opponent(self) -> TargetSpec {
        TargetSpec {
            per: PerPlayer::Opponent,
            ..self.one_for_each_player()
        }
    }

    /// "For each opponent who has three or more poison counters as you cast this spell, ... up to
    /// one target ... from that player's graveyard": [`TargetSpec::for_each_opponent`], of the
    /// opponents with at least `poison` poison counters as the targets are chosen ([CR 601.2c]).
    /// The number is not part of what keeps a target legal, so an opponent who loses counters
    /// before the spell resolves still gives up the card chosen for them. Geth's Summons.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[must_use]
    pub const fn for_each_poisoned_opponent(self, poison: u8) -> TargetSpec {
        TargetSpec {
            per: PerPlayer::PoisonedOpponents(poison),
            ..self.for_each_opponent()
        }
    }

    /// Whether it requires one target of each player's ([`TargetSpec::one_for_each_player`]) or
    /// of each opponent's ([`TargetSpec::one_for_each_opponent`]), where the optional form takes
    /// one of each at most.
    pub const fn one_each(&self) -> bool {
        self.count == 1 && !self.optional && !matches!(self.per, PerPlayer::No)
    }
}
