//! Walking expression nodes: [`SpellCost`], [`Objects`], [`Players`], [`Amount`] and target specs.
//! [`Filter`](crate::filter::Filter) and [`Condition`](crate::effect::Condition) have their own
//! modules.

use crate::continuous::SpellCost;
use crate::effect::{Amount, Objects, PaidAmount, Players, Tally};

use super::{Node, Visit};
use crate::target::CarriedChoice;

impl SpellCost {
    /// Calls `visit` with every part of this change to what a spell costs.
    pub(super) fn walk(&self, visit: Visit) {
        if let SpellCost::LessBy(amount)
        | SpellCost::LessByForKind(_, amount)
        | SpellCost::LessByItsOwn(amount)
        | SpellCost::NextLessBy(amount)
        | SpellCost::MoreBy(amount)
        | SpellCost::LessManaForEach((_, amount)) = *self
        {
            amount.walk(visit);
        }
        if let SpellCost::PartPerSymbol(part, _) = *self {
            part.walk(visit);
        }
        if let SpellCost::NextAffinity(permanents) = *self {
            permanents.walk(visit);
        }
        if let SpellCost::LessPerSharedCardType(objects) = *self {
            objects.walk(visit);
        }
        if let SpellCost::LessPerSameNameInGraveyard { whose } = *self {
            whose.walk(visit);
        }
        if let Some(condition) = self.target_controller_condition() {
            condition.walk(visit);
        }
    }
}

impl Objects {
    pub fn walk(&self, visit: Visit) {
        visit(Node::Objects(self));
        match self {
            Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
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
            | Objects::Creator
            | Objects::Carried
            | Objects::CarriedPart(_)
            | Objects::CarriedYouControl
            | Objects::ExiledWithThis
            | Objects::LastExiledCreatureWithThis
            | Objects::ChosenPermanent
            | Objects::Pair
            | Objects::PutOntoBattlefieldWithThis
            | Objects::AssimilatedWithThis
            | Objects::DiedThisTurnDamagedByThis
            | Objects::NotedByThisStill(_)
            | Objects::RevealedAsNamed
            | Objects::HostOfTarget(_)
            | Objects::OtherExiledWithThis
            | Objects::TopOfYourGraveyard(_)
            | Objects::Convoked => {}
            Objects::DrawnThisTurn(players)
            | Objects::RevealedBy(players)
            | Objects::DiscardedBy(players)
            | Objects::MovedForPlayer(players)
            | Objects::CardsIn { players, .. }
            | Objects::AllButLibraryBottom { players, .. }
            | Objects::GraveyardBottom(players) => {
                players.walk(visit);
            }
            Objects::All { filter, .. } | Objects::Everywhere(filter) => filter.walk(visit),
            Objects::WasAttachedToThis(filter) | Objects::WasAttachedToTarget(_, filter) => {
                filter.walk(visit);
            }
            Objects::InZoneOf {
                players, filter, ..
            }
            | Objects::GraveyardTop { players, filter } => {
                players.walk(visit);
                filter.walk(visit);
            }
            Objects::LibraryTop { players, count } | Objects::LibraryBottom { players, count } => {
                players.walk(visit);
                count.walk(visit);
            }
            Objects::Other(objects)
            | Objects::AttachedToOf(objects)
            | Objects::ExceptThose(objects)
            | Objects::BandedWith(objects)
            | Objects::BlockedEarlierBy(objects)
            | Objects::BlockedOrWasBlockedByThisTurn(objects)
            | Objects::BlockedThisTurnBy(objects) => objects.walk(visit),
            Objects::ExceptThoseOf(objects, players) => {
                objects.walk(visit);
                players.walk(visit);
            }
            Objects::Matching(objects, filter) => {
                objects.walk(visit);
                filter.walk(visit);
            }
            Objects::And(one, other) => {
                one.walk(visit);
                other.walk(visit);
            }
        }
    }
}

impl Players {
    pub fn walk(&self, visit: Visit) {
        visit(Node::Players(self));
        match self {
            Players::You
            | Players::EachOpponent
            | Players::EachPlayer
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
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
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DealtCombatDamageByThisThisTurn
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate => {}
            Players::ControllerOf(objects)
            | Players::OpponentsOfController(objects)
            | Players::OwnerOf(objects)
            | Players::AttackedByThisTurn(objects) => objects.walk(visit),
            Players::ControllerWhenBlockedBy { attacker, blocker } => {
                attacker.walk(visit);
                blocker.walk(visit);
            }
            Players::EachOther(players)
            | Players::YouAnd(players)
            | Players::NextSeated(players, _) => players.walk(visit),
            Players::Who(players, condition) => {
                players.walk(visit);
                condition.walk(visit);
            }
            Players::DidntDiscard(filter) | Players::DidntDiscardCount { filter, .. } => {
                filter.walk(visit);
            }
        }
    }
}

impl Amount {
    /// Calls `visit` with this amount and then with every part inside it.
    pub fn walk(&self, visit: Visit) {
        visit(Node::Amount(self));
        match self {
            // Whatever asks whether an ability reads X finds the X in the exponent.
            Amount::TwoToTheX => Amount::X.walk(visit),
            Amount::Fixed(_)
            | Amount::X
            | Amount::ThatMany
            | Amount::Paid(
                PaidAmount::CountersPaid
                | PaidAmount::TotalPowerPaid
                | PaidAmount::TimesReplicated
                | PaidAmount::SacrificedForSpell
                | PaidAmount::EmergeToughness
                | PaidAmount::TimesPaid(_)
                | PaidAmount::TimesKicked
                | PaidAmount::CrewersThisTurn
                | PaidAmount::ColorSpentOnX(_)
                | PaidAmount::ColorsSpent
                | PaidAmount::ActivationColorsSpent
                | PaidAmount::ActivationManaFrom(_)
                | PaidAmount::ManaSpentOnEntrants
                | PaidAmount::SnowManaSpent
                | PaidAmount::UpkeepManaSpent(_)
                | PaidAmount::CrewPaymentCount,
            )
            | Amount::KeptOnTop
            | Amount::DistinctDieResults
            | Amount::ChosenBefore
            | Amount::NontokensExiledThisWay
            | Amount::CountersPutThisWay
            | Amount::GreatestMovedManaValue
            | Amount::Votes(_)
            | Amount::VotesReceived
            | Amount::DestroyedThisWay
            | Amount::ManaValueDestroyed
            | Amount::Carried
            | Amount::TimesResolvedThisTurn
            | Amount::SpellsCastBefore
            | Amount::YourInstantsAndSorceriesCastBefore
            | Amount::InstantsAndSorceriesCastBefore
            | Amount::GreatestDamageThisTurn
            | Amount::ModesChosen
            | Amount::TriggeringX
            | Amount::TriggeringTargets
            | Amount::PermanentAndSpellColorsThisTurn
            | Amount::ChosenNumber
            | Amount::NotedOnSpell(_)
            | Amount::DieResult
            | Amount::Divided {
                total: crate::effect::DividedTotal::Fixed(_) | crate::effect::DividedTotal::X,
                ..
            }
            | Amount::DividedEvenly {
                total: crate::effect::DividedTotal::Fixed(_) | crate::effect::DividedTotal::X,
                ..
            }
            | Amount::PlayersAttacked
            | Amount::PlayersLost
            | Amount::RemovedFromDraft(_)
            | Amount::HighestNotedInDraft(_) => {}
            Amount::WereAttached(filter)
            | Amount::WerePermanents(filter)
            | Amount::DestroyedMatching(filter)
            | Amount::SacrificedMatching(filter)
            | Amount::PowerExiledMatching(filter)
            | Amount::AttachedToRecipient(filter) => filter.walk(visit),
            Amount::DevouredMatching(objects, filter) => {
                objects.walk(visit);
                filter.walk(visit);
            }
            Amount::Count(objects)
            | Amount::GreatestSharingCreatureType(objects)
            | Amount::AbilitiesAmong(_, objects)
            | Amount::Greatest(_, objects)
            | Amount::Least(_, objects)
            | Amount::Distinct(_, objects)
            | Amount::AllCounters(objects)
            | Amount::MatchingManaValues(objects)
            | Amount::UnlockedDoors(objects)
            | Amount::BushidoPoints(objects)
            | Amount::DamageTakenThisTurn(objects)
            | Amount::TimesRegeneratedThisTurn(objects) => objects.walk(visit),
            Amount::DamageTakenFromThisTurn { victim, by } => {
                victim.walk(visit);
                by.walk(visit);
            }
            Amount::DamageTakenThisTurnFrom(victim, sources) => {
                victim.walk(visit);
                sources.walk(visit);
            }
            Amount::Times(_, amount)
            | Amount::Plus(_, amount)
            | Amount::AtMost(_, amount)
            | Amount::DividedBy { of: amount, .. }
            | Amount::Half { of: amount, .. }
            | Amount::Fraction { of: amount, .. }
            | Amount::OfEach(amount)
            | Amount::AsCast(amount)
            | Amount::Divided {
                total:
                    crate::effect::DividedTotal::Of(amount) | crate::effect::DividedTotal::UpTo(amount),
                ..
            }
            | Amount::DividedEvenly {
                total:
                    crate::effect::DividedTotal::Of(amount) | crate::effect::DividedTotal::UpTo(amount),
                ..
            } => amount.walk(visit),
            // The number read is the one the reflexive trigger carries.
            Amount::Divided {
                total: crate::effect::DividedTotal::Carried,
                ..
            }
            | Amount::DividedEvenly {
                total: crate::effect::DividedTotal::Carried,
                ..
            } => Amount::Carried.walk(visit),
            Amount::Life(players)
            | Amount::UnspentMana(players)
            | Amount::UnspentManaOf(players, _)
            | Amount::Devotion { players, .. }
            | Amount::PlayerCounters(players, _)
            | Amount::ThoseOf(players)
            | Amount::ShuffledFor(players)
            | Amount::DiscardedThisWayBy(players)
            | Amount::LifePaidThisWayBy(players)
            | Amount::ManaPaidThisWayBy(players)
            | Amount::DamageDealtByThisToPlayerThisTurn(players)
            | Amount::Speed(players)
            | Amount::CompletedDungeonsDistinct(players)
            | Amount::AllPlayerCounters(players)
            | Amount::PlayerCount(players)
            | Amount::StartingLife(players)
            | Amount::LifeAsTurnBegan(players)
            | Amount::UntappedLandsAsTurnBegan(players)
            | Amount::LandsPlayedThisTurn(players)
            | Amount::CommanderCasts(players)
            | Amount::GreatestCommanderManaValue(players)
            | Amount::IdentityColors(players)
            | Amount::Party(players) => players.walk(visit),
            Amount::Tally(players, tally, _) => {
                players.walk(visit);
                if let Tally::EnteredMatching(filter)
                | Tally::CreatedMatching(filter)
                | Tally::SpellsCastMatching(filter)
                | Tally::DamageTakenFrom(filter)
                | Tally::GreatestCastManaValue(filter)
                | Tally::SacrificedMatching(filter)
                | Tally::PowerDied(filter)
                | Tally::ZoneMoves(crate::ZoneMoves { filter, .. }) = tally
                {
                    filter.walk(visit);
                }
            }
            Amount::Difference(from, less)
            | Amount::AbsoluteDifference(from, less)
            | Amount::Sum(from, less)
            | Amount::Quotient(from, less) => {
                from.walk(visit);
                less.walk(visit);
            }
            Amount::Most(players, amount)
            | Amount::Fewest(players, amount)
            | Amount::PlayersWithMore(players, amount)
            | Amount::PlayersWithAtLeastMore(players, _, amount) => {
                players.walk(visit);
                amount.walk(visit);
            }
            Amount::PlayersWho(players, condition) => {
                players.walk(visit);
                condition.walk(visit);
            }
            Amount::If {
                condition,
                then,
                otherwise,
            } => {
                condition.walk(visit);
                then.walk(visit);
                otherwise.walk(visit);
            }
            Amount::Power(objects)
            | Amount::DamageBySourceThisTurn(objects)
            | Amount::BasePower(objects)
            | Amount::Toughness(objects)
            | Amount::Devoured(objects)
            | Amount::TimesMutated(objects)
            | Amount::CastsOfCommander(objects)
            | Amount::NotedLifeTotal(objects)
            | Amount::Paid(
                PaidAmount::EntryLifePaid(objects)
                | PaidAmount::LifePaidToActivate(objects)
                | PaidAmount::ManaSpent(objects)
                | PaidAmount::TimesKickedOf(objects)
                | PaidAmount::ColorsSpentOf(objects)
                | PaidAmount::ColorSpent(objects, _)
                | PaidAmount::ManaSpentFrom { objects, .. }
                | PaidAmount::ManaSpentFromType { objects, .. },
            )
            | Amount::ManaValue(objects)
            | Amount::TotalToxic(objects)
            | Amount::ColorsOf(objects)
            | Amount::ManaSymbols { objects, .. }
            | Amount::ChosenColorsOf(objects)
            | Amount::AttacksThisTurn(objects)
            | Amount::GreatestExiledThisTurn(objects)
            | Amount::LargestStoredResultGroup(objects)
            | Amount::NotedTypes(objects)
            | Amount::CreatureTypesOf(objects)
            | Amount::TypeWordCount(objects)
            | Amount::GenericInCost(objects)
            | Amount::ExcessDamage(objects)
            | Amount::Counters(objects, _) => objects.walk(visit),
            Amount::NameStickers { on, .. } => {
                if let Some(objects) = on {
                    objects.walk(visit);
                }
            }
            Amount::StickerTotal { on, .. } => on.walk(visit),
        }
    }
}

impl crate::target::TargetSpec {
    /// Calls `visit` with what the spec may target and the amounts that bound it.
    pub(super) fn walk(&self, visit: Visit) {
        self.filter.walk(visit);
        if let Some((_, amount)) = self.total {
            amount.walk(visit);
        }
        if let Some(amount) = self.up_to_amount {
            amount.walk(visit);
        }
        if let Some(condition) = self.only_as_chosen {
            condition.walk(visit);
        }
        if let Some(
            CarriedChoice::OpponentsWithMore(amount) | CarriedChoice::OpponentsWithFewer(amount),
        ) = self.chosen_by_carried
        {
            amount.walk(visit);
        }
    }
}
