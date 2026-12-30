//! Walking expression nodes: [`Filter`], [`Objects`], [`Players`], [`Amount`] and [`Condition`].

use crate::continuous::SpellCost;
use crate::effect::{Amount, Condition, Objects, PaidAmount, Players, Tally};
use crate::filter::Filter;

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

impl Filter {
    /// Calls `visit` with this filter and then with every part inside it.
    #[allow(clippy::too_many_lines, reason = "one arm per filter")]
    pub fn walk(&self, visit: Visit) {
        visit(Node::Filter(self));
        match self {
            Filter::Any
            | Filter::Chosen(_)
            | Filter::ChosenNumberIs(_)
            | Filter::Types(_)
            | Filter::Supertypes(_)
            | Filter::Historic
            | Filter::SubtypeWord(_)
            | Filter::ColorWords(_)
            | Filter::Colorless
            | Filter::SharesColorWithThis
            | Filter::Colored
            | Filter::ColorNotedInDraft
            | Filter::Attacking
            | Filter::AttackingYouOrYourPlaneswalkers
            | Filter::AttackingAlone
            | Filter::Unblocked
            | Filter::Blocking
            | Filter::Blocked
            | Filter::EnteredThisTurn
            | Filter::CameUnderControlThisTurn
            | Filter::PutIntoGraveyardThisCombat
            | Filter::PutIntoGraveyardThisTurn { .. }
            | Filter::DiscardedByYouThisTurn
            | Filter::GraveArrival(_)
            | Filter::DealtDamageThisTurn
            | Filter::DealtNoncombatDamageThisTurn
            | Filter::WasCast
            | Filter::RepresentedByCard
            | Filter::SpellCastOrdinalThisTurn(_)
            | Filter::HasDealtDamage
            | Filter::HasDealtCombatDamage
            | Filter::DealtDamageAsSourceThisTurn
            | Filter::DealtCombatDamageToYouThisTurn
            | Filter::AttackedYouThisTurn
            | Filter::DealtDamageToYouThisTurn
            | Filter::EnteredSinceYourLastTurnEnded
            | Filter::EnteredUnderYouThisTurn
            | Filter::PutPlusOneCounterOnThisTurn
            | Filter::PutCounterOnThisTurn
            | Filter::AttackedThisCombat
            | Filter::EnlistedThisCombat
            | Filter::TurnedUpThisTurn
            | Filter::Past(_)
            | Filter::ActivatedThisTurn
            | Filter::CouldHaveAttackedThisTurn
            | Filter::BlockedThisTurn
            | Filter::AttackedThisTurn
            | Filter::AttackedOrBlockedSinceYourLastUpkeep
            | Filter::WithCounter(_)
            | Filter::CountersAtLeast(..)
            | Filter::OwnedByController
            | Filter::Tapped
            | Filter::Token
            | Filter::Commander
            | Filter::NameFirstPrintedIn(_)
            | Filter::Named(_)
            | Filter::NameNotedInDraft
            | Filter::ManaCostIs(_)
            | Filter::ManaCostHasX
            | Filter::ManaCostHasColor(_)
            | Filter::HasPhyrexianMana
            | Filter::Keywords(_)
            | Filter::HasWarp
            | Filter::HasForetell
            | Filter::WasKicked
            | Filter::Warped
            | Filter::Foretold
            | Filter::Suspended
            | Filter::Goaded
            | Filter::Renowned
            | Filter::Suspected
            | Filter::Prepared
            | Filter::Greatest(..)
            | Filter::SameNameAsSpellCastThisTurn
            | Filter::GreatestOfController(..)
            | Filter::LeastOfController(..)
            | Filter::Least(..)
            | Filter::Unpaired
            | Filter::FaceDown
            | Filter::Transformed
            | Filter::Nameless
            | Filter::Saddled
            | Filter::HasFlashback
            | Filter::HasFreerunning
            | Filter::HasDisguise
            | Filter::HasMadness
            | Filter::HasMorph
            | Filter::HasProtection
            | Filter::HasPartner
            | Filter::HasAwaken
            | Filter::HasMutate
            | Filter::HasCascade
            | Filter::HasDisturb
            | Filter::HasEmbalm
            | Filter::HasEternalize
            | Filter::HasKicker
            | Filter::HasCycling
            | Filter::HasUnearth
            | Filter::HasLevelUp
            | Filter::HasModular
            | Filter::HasFading
            | Filter::HasSuspend
            | Filter::CreatedWithThis
            | Filter::CommanderKeyword(_)
            | Filter::HasAdventure
            | Filter::EnchantsCreature
            | Filter::DoubleFaced
            | Filter::Modal
            | Filter::CastFrom(_)
            | Filter::CrewedByThisThisTurn
            | Filter::BandedWithThis
            | Filter::CrewedOrSaddledThisThisTurn
            | Filter::CrewedThisThisTurn
            | Filter::DealtDamageByThisThisTurn
            | Filter::Modified
            | Filter::Equipped
            | Filter::Enchanted { .. }
            | Filter::EnchantedByYou
            | Filter::Multicolored
            | Filter::ColorCount(_)
            | Filter::EnchantedByAnother
            | Filter::SharesCreatureTypeWithThis
            | Filter::HasActivatedAbility
            | Filter::HasNonManaActivatedAbility
            | Filter::HasTapAbility
            | Filter::SharesColorWithLibraryTop
            | Filter::SharesMostCommonColor
            | Filter::SharesColorWithLastSpellCast
            | Filter::SharesColorWithActivationMana
            | Filter::HasManaAbility
            | Filter::CouldProduceColorless
            | Filter::WithToxic
            | Filter::NoAbilities
            | Filter::InZone(_) => {}
            Filter::Whose(players)
            | Filter::Owned(players)
            | Filter::RingBearer(players)
            | Filter::AttackingPlayer(players)
            | Filter::AttackingPlayerOrPlaneswalkers(players)
            | Filter::ProtectedBy(players)
            | Filter::GreatestAmong(_, _, players)
            | Filter::AttachedToPlayer(players) => {
                players.walk(visit);
            }
            Filter::Stat { value, .. } => {
                if let crate::StatValue::Amount(amount) = value {
                    amount.walk(visit);
                }
            }
            Filter::SameNameAs(objects)
            | Filter::SameNameAsSplicedOnto(objects)
            | Filter::SharesCardTypeWith(objects)
            | Filter::SharesCreatureTypeWithObjects(objects)
            | Filter::SharesColorWithObjects(objects)
            | Filter::SharesOneOf(_, objects)
            | Filter::CouldBeTargetedBy(objects)
            | Filter::EnchantableByAll(objects)
            | Filter::CouldEnchant(objects)
            | Filter::OneOf(objects)
            | Filter::AttachedTo(objects)
            | Filter::InCombatWith(_, objects)
            | Filter::AttackingSameAs(objects)
            | Filter::AttackingAnotherPlayerThan(objects) => {
                objects.walk(visit);
            }
            Filter::Targets { what, .. } => match what {
                crate::Recipients::Players(players) => players.walk(visit),
                crate::Recipients::Permanents(objects) | crate::Recipients::AttackedBy(objects) => {
                    objects.walk(visit);
                }
                crate::Recipients::Both(players, objects) => {
                    players.walk(visit);
                    objects.walk(visit);
                }
                crate::Recipients::PlayersWho(players, condition) => {
                    players.walk(visit);
                    condition.walk(visit);
                }
                crate::Recipients::TargetAndCreatures(spec) => {
                    Players::Target(*spec).walk(visit);
                    Objects::Target(*spec).walk(visit);
                }
                crate::Recipients::RandomOpponent => {}
            },
            Filter::Not(filter)
            | Filter::TargetedByAbilityOf(filter)
            | Filter::SharesNameWithAnother(filter)
            | Filter::SharesCreatureTypeWith(filter)
            | Filter::SharesColorWith(filter)
            | Filter::SharesLandTypeWith(filter)
            | Filter::EquippedWith(filter)
            | Filter::ControllerControls(filter)
            | Filter::ControllerHasAtMost(_, filter)
            | Filter::DealtDamageByMatchingThisTurn(filter)
            | Filter::BlockedOrBlockedByMatchingThisTurn(filter)
            | Filter::ControlledByDealtCombatDamageBy {
                sources: filter, ..
            } => filter.walk(visit),
            Filter::All(filters) | Filter::AnyOf(filters) => {
                for filter in *filters {
                    filter.walk(visit);
                }
            }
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
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft
            | Players::LeastLife => {}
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
    #[allow(clippy::too_many_lines, reason = "one arm per amount")]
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
            | Amount::RemovedFromDraft
            | Amount::HighestNotedInDraft => {}
            Amount::WereAttached(filter)
            | Amount::WerePermanents(filter)
            | Amount::DestroyedMatching(filter)
            | Amount::SacrificedMatching(filter)
            | Amount::PowerExiledMatching(filter) => filter.walk(visit),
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
            | Amount::Sum(from, less) => {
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
            | Amount::NotedTypes(objects)
            | Amount::CreatureTypesOf(objects)
            | Amount::TypeWordCount(objects)
            | Amount::ExcessDamage(objects)
            | Amount::Counters(objects, _) => objects.walk(visit),
        }
    }
}

impl Condition {
    /// Calls `visit` with this condition and then with every part inside it.
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per condition.
    pub fn walk(&self, visit: Visit) {
        visit(Node::Condition(self));
        match self {
            Condition::SharesProducedColor(objects) => objects.walk(visit),
            Condition::CardsAboveInGraveyard(objects, filter, _) => {
                objects.walk(visit);
                filter.walk(visit);
            }
            Condition::Did
            | Condition::DidEach
            | Condition::PowerBecameThisWay(_)
            | Condition::SearchedLibraryThisWay
            | Condition::DealtDamageToPlayer
            | Condition::WonFlip
            | Condition::WonClash
            | Condition::RolledAtLeast(_)
            | Condition::AbilityNotUsedThisTurn
            | Condition::ActivatedAtLeastThisTurn(_)
            | Condition::CycledThisNameAtLeast(_)
            | Condition::OneSourceDealtAtLeast(_)
            | Condition::CastAnotherOfThisName
            | Condition::EchoDue
            | Condition::WasBlockingAtDeath
            | Condition::PlayedLandThisTurn
            | Condition::StartingDeckAtLeast(_)
            | Condition::CameUnderControlThisTurn
            | Condition::HasAnotherActivatedAbility
            | Condition::TributeNotPaid
            | Condition::ChoseOtherRingBearer
            | Condition::AttackingDesignation(_)
            | Condition::IsExtraTurn
            | Condition::DefenderAtMaxOpponentLife
            | Condition::DeclareAttackersWithMultipleDefenders
            | Condition::MostCommonColor(_)
            | Condition::ItIs(_)
            | Condition::Paid(_)
            | Condition::SpentMana(_)
            | Condition::ActivationSpentFrom(_)
            | Condition::SpentSnowMana
            | Condition::SpentSnowManaOfSpellsColor
            | Condition::ActivationCostHasX
            | Condition::ActivationCostHasTap
            | Condition::AnotherPlayerSpentManaToCast
            | Condition::RemovedLoyaltyAtLeast(_)
            | Condition::ExploitedByThis
            | Condition::EnteredWithThisAbility
            | Condition::FirstOfTurn(_)
            | Condition::DealtCombatDamageWithTypeOfThis
            | Condition::During { turn: None, .. } => {}
            Condition::During {
                turn: Some(players),
                ..
            }
            | Condition::DrewInDrawStep(players)
            | Condition::HadNoCardsInHandAtTurnStart(players)
            | Condition::BeganAsMonarch(players)
            | Condition::BentAll(players)
            | Condition::FaceDownPlay(players)
            | Condition::DealtExcessDamage(players)
            | Condition::BeenAttackedThisStep(players)
            | Condition::AttackedYouLastTurn(players)
            | Condition::AttackedYouThisCombat(players)
            | Condition::HigherLifeThanAnotherOpponent(players)
            | Condition::TurnOf(players)
            | Condition::StartingPlayer(players)
            | Condition::Holds(players, _)
            | Condition::RingTempted { players, .. }
            | Condition::TurnsBegun(players, ..)
            | Condition::BegunExtraTurnThisGame(players)
            | Condition::CompletedDungeon(players)
            | Condition::CompletedDungeonNamed(players, _)
            | Condition::AttackedWithTotalPower(players, _)
            | Condition::AttackedWithThis(players)
            | Condition::DealtCombatDamageByThis(players)
            | Condition::CastSpellOfColor(players, _) => players.walk(visit),
            Condition::AttackedPlayerThisTurn {
                attacker: first,
                defender: second,
            }
            | Condition::IsPlayer(first, second) => {
                first.walk(visit);
                second.walk(visit);
            }
            Condition::AttackedPlayerThisTurnWith {
                attacker,
                filter,
                defender,
            } => {
                attacker.walk(visit);
                filter.walk(visit);
                defender.walk(visit);
            }
            Condition::CastSpellThisTurn(players, filter)
            | Condition::AttackedWith(players, filter)
            | Condition::AttackedWithAtLeast(players, filter, _)
            | Condition::PutCounterOnThisTurn(players, filter)
            | Condition::AttackedWithThisCombat(players, filter)
            | Condition::DealtCombatDamageBy {
                players,
                sources: filter,
            }
            | Condition::DealtCombatDamageWith {
                players,
                sources: filter,
            }
            | Condition::SacrificedThisTurn(players, filter)
            | Condition::EnteredThisTurnUnder {
                players, filter, ..
            }
            | Condition::EnteredLastTurnUnder {
                players, filter, ..
            } => {
                players.walk(visit);
                filter.walk(visit);
            }
            // It reads what the cost returned, as an expression that names that does.
            Condition::ReturnedLandHadNonbasicType => {
                Objects::Paid(crate::CostAction::ReturnToHand).walk(visit);
            }
            Condition::CrewedThisTurnBy(filter)
            | Condition::CastAnother(filter)
            | Condition::UnattachedFrom(filter) => {
                filter.walk(visit);
            }
            Condition::FirstCastThisTurn { filters, .. } => {
                for filter in *filters {
                    filter.walk(visit);
                }
            }
            Condition::Compare(left, _, right) => {
                left.walk(visit);
                right.walk(visit);
            }
            Condition::ShareNameAtLeast { among, .. } => among.walk(visit),
            Condition::Is(objects, filter) | Condition::CardIs(objects, filter) => {
                objects.walk(visit);
                filter.walk(visit);
            }
            Condition::PutCounterThisTurn(players, objects, _) => {
                players.walk(visit);
                objects.walk(visit);
            }
            Condition::EnteredThisTurn(objects)
            | Condition::FirstTimeTappedThisTurn(objects)
            | Condition::FirstCountersThisTurn(objects)
            | Condition::FirstCountersOfKindThisTurn(objects, _)
            | Condition::ReceivedCounterThisTurn(objects)
            | Condition::WasCastWith(objects, _)
            | Condition::Token(objects)
            | Condition::StartedTurnUntapped(objects)
            | Condition::OnBattlefield(objects)
            | Condition::StrictlyGreatestPower(objects)
            | Condition::Cast(objects)
            | Condition::CastFrom(objects, _)
            | Condition::YouDiscarded(objects)
            | Condition::Monstrous(objects)
            | Condition::AttackingBattle(objects)
            | Condition::AttackingAlone(objects)
            | Condition::AttackingThatPlayerAlone(objects)
            | Condition::FoughtAlone(objects)
            | Condition::AttackedOrBlockedThisCombat(objects)
            | Condition::HadToAttackThisCombat(objects)
            | Condition::AttackedAlongside(objects, _)
            | Condition::AttackedBattleThisTurn(objects)
            | Condition::DealtCombatDamageToCreatureThisTurn(objects)
            | Condition::DamagedAnotherCreatureThisTurn(objects)
            | Condition::FoughtThisTurn(objects)
            | Condition::ReceivedExcessThisTurn(objects)
            | Condition::ColoredManaSymbolsAtLeast(objects, _)
            | Condition::HasSingleTarget(objects)
            | Condition::TargetsControlledCommander(objects)
            | Condition::ControlsNoneOf(objects)
            | Condition::Renowned(objects)
            | Condition::Paired(objects)
            | Condition::PairedWithSoulbond(objects)
            | Condition::ShareCardType(objects)
            | Condition::AllShareCardType(objects)
            | Condition::ShareColor(objects)
            | Condition::SameColors(objects)
            | Condition::HasChosenName(objects) => {
                objects.walk(visit);
            }
            Condition::DamageHistory(damage) => {
                if let Some(spells) = damage.spells() {
                    spells.walk(visit);
                }
            }
            Condition::PlayerCastSameNameThisTurn(players, objects) => {
                players.walk(visit);
                objects.walk(visit);
            }
            Condition::EnteredOrCastFromYour(_) | Condition::EnteredUncast => {
                Objects::TriggeredOn.walk(visit);
            }
            Condition::WasControlledBy(objects, players)
            | Condition::AnyWasControlledBy(objects, players) => {
                objects.walk(visit);
                players.walk(visit);
            }
            Condition::MeldPair(partner) => partner.walk(visit),
            Condition::ExiledMatching(filter) => filter.walk(visit),
            Condition::Not(condition) | Condition::AsCast(condition) => condition.walk(visit),
            Condition::All(conditions) | Condition::Any(conditions) => {
                for condition in *conditions {
                    condition.walk(visit);
                }
            }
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
        if let Some(CarriedChoice::OpponentsWithMore(amount)) = self.chosen_by_carried {
            amount.walk(visit);
        }
    }
}
