//! Whether [`Objects`] or [`Players`] mean something only as a spell or ability resolves.

use super::{Objects, Players};

impl Objects {
    /// Whether this means something only a resolving spell or ability has: its targets, or
    /// what an instruction before acted on. An expression that does can be read for a
    /// resolution and for nothing else, a static ability least of all
    /// ([`crate::LayerSpec::needs_a_resolution`]).
    pub const fn needs_a_resolution(&self) -> bool {
        match self {
            Objects::And(one, other) => one.needs_a_resolution() || other.needs_a_resolution(),
            Objects::This
            | Objects::AttachedTo
            | Objects::Creator
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::Convoked
            | Objects::TopOfYourGraveyard(_)
            | Objects::WasAttachedToThis(_) => false,
            Objects::Target(_)
            | Objects::WasAttachedToTarget(..)
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::Those
            | Objects::VoteLeaders
            | Objects::Each
            | Objects::LastOfThose
            | Objects::GotCounters
            | Objects::LookedAt
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::CounteredSources
            | Objects::SourcesToCounter
            | Objects::Tapped
            | Objects::CreatedThisWay
            | Objects::Milled
            | Objects::Discarded
            | Objects::ExiledThisWay
            | Objects::ExiledForThisCost
            | Objects::PutIntoGraveyardThisWay
            | Objects::Paid(_)
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::TriggeringSpellTarget
            | Objects::TriggeredDealer
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::LibraryBottom { .. }
            | Objects::GraveyardTop { .. }
            | Objects::GraveyardBottom(_)
            | Objects::AllButLibraryBottom { .. }
            | Objects::RevealedBy(_)
            | Objects::RevealedAsNamed
            | Objects::DiscardedBy(_)
            | Objects::MovedForPlayer(_)
            | Objects::ExceptThose(_)
            | Objects::BandedWith(_)
            | Objects::BlockedEarlierBy(_)
            | Objects::BlockedThisTurnBy(_)
            | Objects::BlockedOrWasBlockedByThisTurn(_)
            | Objects::ExceptThoseOf(..) => true,
            Objects::Matching(objects, filter) => {
                objects.needs_a_resolution() || filter.needs_a_resolution()
            }
            Objects::All { filter, .. } | Objects::Everywhere(filter) => {
                filter.needs_a_resolution()
            }
            Objects::InZoneOf {
                players, filter, ..
            } => players.needs_a_resolution() || filter.needs_a_resolution(),
            // "As long as the top card of your library is black" asks about it with no resolution.
            Objects::LibraryTop { players, count } => {
                players.needs_a_resolution() || count.needs_a_resolution()
            }
            Objects::CardsIn { players, .. } | Objects::DrawnThisTurn(players) => {
                players.needs_a_resolution()
            }
            Objects::Other(objects) | Objects::AttachedToOf(objects) => {
                objects.needs_a_resolution()
            }
        }
    }
}

impl Players {
    /// Whether this means something only a resolving spell or ability has
    /// ([`Objects::needs_a_resolution`]): its targets, or the player an instruction is being
    /// done for.
    pub const fn needs_a_resolution(&self) -> bool {
        match self {
            Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::Enchanted
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::WhoChose(_)
            | Players::Chosen => false,
            Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::OneOfChosen
            | Players::OtherChosen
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
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient => true,
            // The kernel finds the seat beside any player it can name itself.
            Players::NextSeated(of, _) => of.needs_a_resolution(),
            Players::ControllerOf(objects)
            | Players::OpponentsOfController(objects)
            | Players::OwnerOf(objects) => objects.needs_a_resolution(),
            Players::EachOther(players) | Players::YouAnd(players) => players.needs_a_resolution(),
            Players::Who(players, condition) => {
                players.needs_a_resolution() || condition.needs_a_resolution()
            }
        }
    }
}
