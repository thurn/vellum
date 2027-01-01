//! What a permanent put onto the battlefield attacking attacks.

use super::Players;

/// What a permanent put onto the battlefield attacking attacks ([`crate::PutOnto::attacking`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Attacking {
    /// What the creature returned to its owner's hand to pay the ability's cost was attacking,
    /// as ninjutsu says ([CR 702.49c]): "The creature put onto the battlefield with the ninjutsu
    /// ability enters attacking the same player, planeswalker, or battle as the creature that
    /// was returned to its owner's hand." Ninja of the Deep Hours and Moon-Circuit Hacker put
    /// themselves onto the battlefield this way.
    ///
    /// [CR 702.49c]: https://yawgatog.com/resources/magic-rules/#R70249c
    WhatCostAttacked,
    /// The named player or a planeswalker they control. With no player specified, battles
    /// are also legal ([CR 508.4]): "its controller chooses which
    /// defending player, planeswalker a defending player controls, or battle a defending
    /// player protects it's attacking". "Tapped and attacking" is [`Defenders::EachOpponent`]
    /// (Hero of Bladehold); "attacking that player" is [`Defenders::ThatPlayer`] (Adeline,
    /// Resplendent Cathar).
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    Players(Defenders),
    /// "Attacking that opponent": the player the instruction is being done for, never a
    /// planeswalker or battle of theirs, so nothing is asked. A permanent put onto the
    /// battlefield attacking a specified player attacks them ([CR 508.4]): "its controller
    /// chooses which defending player, planeswalker a defending player controls, or battle a
    /// defending player protects it's attacking ... (unless the effect that put it onto the
    /// battlefield specifies what it's attacking)". Mardu Siegebreaker.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    ThatPlayer,
}

impl Attacking {
    /// The players an arrival attacks one of, if it names any.
    pub const fn defenders(self) -> Option<&'static Players> {
        match self {
            Attacking::WhatCostAttacked => None,
            Attacking::Players(defenders) => Some(defenders.players()),
            Attacking::ThatPlayer => Some(&Players::ThatPlayer),
        }
    }
}

/// The players a permanent put onto the battlefield attacking may attack
/// ([`Attacking::Players`]): the [`Players`] an attack names, held in one byte rather than
/// the 48 of a [`Players`] so that [`crate::Effect`] keeps its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Defenders {
    /// "Attacking" with no player named: any defending player, as Hero of Bladehold's Soldiers
    /// attack. Those are the opponents of the attacking player, who may be an opponent of the
    /// ability's controller ([CR 508.4]). Najeela, the Blade-Blossom.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    EachOpponent,
    /// [`Players::ThatPlayer`]: Adeline, Resplendent Cathar's "that player".
    ThatPlayer,
    /// [`Players::DefendingPlayer`]: "the defending player".
    DefendingPlayer,
}

impl Defenders {
    /// The players `players` names, which must be one an attack can name.
    ///
    /// # Panics
    ///
    /// At compile time, in a card's constant, for any other [`Players`].
    pub const fn of(players: Players) -> Defenders {
        match players {
            Players::EachOpponent => Defenders::EachOpponent,
            Players::ThatPlayer => Defenders::ThatPlayer,
            Players::DefendingPlayer => Defenders::DefendingPlayer,
            Players::You
            | Players::EachPlayer
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_)
            | Players::Enchanted
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..) => panic!("a token can attack only an opponent or that player"),
        }
    }

    /// The players these are.
    pub const fn players(self) -> &'static Players {
        match self {
            Defenders::EachOpponent => &Players::EachOpponent,
            Defenders::ThatPlayer => &Players::ThatPlayer,
            Defenders::DefendingPlayer => &Players::DefendingPlayer,
        }
    }
}
