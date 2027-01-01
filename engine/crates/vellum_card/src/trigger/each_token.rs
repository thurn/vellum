//! Which events an ability triggers on once for a whole stack of alike tokens.

use crate::TriggerEvent;

impl TriggerEvent {
    /// Whether an ability that triggers on this is about one permanent, so that it triggers once for
    /// each token of a stack that the event happened to, and each time names one of them. The events
    /// of the first arms happen once for several permanents, or to none, so that what the ability
    /// names may be a whole stack. An ability that says "one or more" ([`crate::Trigger::batched`])
    /// asks for less than this answers.
    pub const fn names_one_permanent(&self) -> bool {
        match self {
            // The permanents that attacked, dealt damage, were created, phased out, untapped or died
            // together.
            TriggerEvent::PlayerAttacks(..)
            | TriggerEvent::AttacksWith(..)
            | TriggerEvent::AttacksWithAtLeast(..)
            | TriggerEvent::CreatesTokens
            | TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::CombatDamageToPlayersTogether(..)
            | TriggerEvent::OpponentsHitTogether
            | TriggerEvent::PhasesOut
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::DiesTotalingPower
            // No permanent. An ability on one of these may have been made to carry some.
            | TriggerEvent::Step(..)
            | TriggerEvent::FirstStep(..)
            | TriggerEvent::MainPhase
            | TriggerEvent::State(..)
            | TriggerEvent::PermanentState { .. }
            | TriggerEvent::Reflexive
            | TriggerEvent::ReturnedByThis => false,
            TriggerEvent::Enters
            | TriggerEvent::EntersFrom(..)
            | TriggerEvent::EntersFromOrCastFrom(..)
            | TriggerEvent::EntersCounting(..)
            | TriggerEvent::PlaysLand
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersUnplayed
            | TriggerEvent::EntersFromOutsideHand
            | TriggerEvent::PutOntoBattlefieldBy
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::Leaves
            | TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::AbilityTriggers { .. }
            | TriggerEvent::CreatesTokenEach
            | TriggerEvent::Casts
            | TriggerEvent::Discards
            | TriggerEvent::Draws(..)
            | TriggerEvent::BecomesTarget
            | TriggerEvent::Mutates
            | TriggerEvent::DealsDamage { .. }
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::BecomesRenowned
            | TriggerEvent::Fights
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::Chapter { .. }
            | TriggerEvent::FinalSagaChapterResolves
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(..)
            | TriggerEvent::BecomesTargetOfSpellOf(..)
            | TriggerEvent::BecomesTargetOfAbilityOf(..)
            | TriggerEvent::BecomeTargetOfActivatedAbility
            | TriggerEvent::AbilityTargetingOnly
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpell
            | TriggerEvent::PutOntoStack
            | TriggerEvent::ChoosesTargets
            | TriggerEvent::PhasesIn
            | TriggerEvent::ClassLevel(..)
            | TriggerEvent::CastsFrom(..)
            | TriggerEvent::CastUsingTeamwork
            | TriggerEvent::PlaysFrom { .. }
            | TriggerEvent::Blocks { .. }
            | TriggerEvent::Takes(..)
            | TriggerEvent::Miracle
            | TriggerEvent::Room(..)
            | TriggerEvent::PutIntoGraveyard { .. }
            | TriggerEvent::PutIntoGraveyardFrom(..)
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::ReturnedFromGraveyardToHand
            | TriggerEvent::PutIntoExile { .. }
            | TriggerEvent::PermanentOrCardPutIntoExile { .. }
            | TriggerEvent::DiesOrExiled
            | TriggerEvent::DiesOrPutIntoCommandZone
            | TriggerEvent::LeavesWithoutDying
            | TriggerEvent::ReturnedToHand
            | TriggerEvent::ExiledToCraft
            | TriggerEvent::BecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlockedOnce
            | TriggerEvent::BecomesBlockedByAtLeast(..)
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::LastCounterRemoved(..)
            | TriggerEvent::CountersRemoved(..)
            | TriggerEvent::IsDealtDamage { .. }
            | TriggerEvent::IsDealtDamageAtLeast(..)
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
            | TriggerEvent::Exploits
            | TriggerEvent::ExploitsMatching(..)
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::PlaysThisWay
            | TriggerEvent::Trains
            | TriggerEvent::Evolves
            | TriggerEvent::Mentors
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::Taps
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::DamagePreventedTo(..)
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::Sacrifices
            | TriggerEvent::SacrificedWhileCasting(..)
            | TriggerEvent::CommitsCrime
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::Copies
            | TriggerEvent::GainsLife
            | TriggerEvent::GainsLifeFromSpell(..)
            | TriggerEvent::GetsCounters(..)
            | TriggerEvent::LosesLife
            | TriggerEvent::LosesExactLife(..)
            | TriggerEvent::PlayerLoses
            | TriggerEvent::CountersPut(..)
            | TriggerEvent::CountersPutOnAny(..)
            | TriggerEvent::CounterThreshold { .. }
            | TriggerEvent::CountersPutAnywhere
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed
            | TriggerEvent::RingTempts
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::Cycles
            | TriggerEvent::Acts(..)
            | TriggerEvent::Mana(..)
            | TriggerEvent::AttacksWithOther(..)
            | TriggerEvent::ControlChanges { .. }
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::BecomesAttached { .. }
            | TriggerEvent::EntersAttached(..)
            | TriggerEvent::BecomesUnattached
            | TriggerEvent::RolledDice
            | TriggerEvent::DiceKept
            | TriggerEvent::RolledNatural(..)
            | TriggerEvent::NaturalMaximum
            | TriggerEvent::RolledAtLeast(..)
            | TriggerEvent::RolledValue(..)
            | TriggerEvent::RolledDieInRange { .. }
            | TriggerEvent::RolledNthDie(..)
            | TriggerEvent::RollsDie
            | TriggerEvent::WinsCoinFlip
            | TriggerEvent::LosesCoinFlip
            | TriggerEvent::CumulativeUpkeepPaid
            | TriggerEvent::CumulativeUpkeepUnpaid
            | TriggerEvent::PaidAction
            | TriggerEvent::DiscardedByOpponent
            | TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn
            | TriggerEvent::HauntedCreatureDies
            | TriggerEvent::PutIntoGraveyardByResolving
            | TriggerEvent::DestroyedByOpponentSpellOrAbility
            | TriggerEvent::Destroyed
            | TriggerEvent::PutIntoGraveyardByOpponent
            | TriggerEvent::DrawsChosenName
            | TriggerEvent::OpponentsLostLifeTogether
            | TriggerEvent::PutIntoLibrary
            | TriggerEvent::PutIntoCommandZone
            | TriggerEvent::Exactly(..)
            | TriggerEvent::ExiledFromLibrary { .. }
            | TriggerEvent::ExiledFromHandOrByYou
            | TriggerEvent::MillsBatch
            | TriggerEvent::VotingFinished
            | TriggerEvent::OpenedAttraction
            | TriggerEvent::Visited
            | TriggerEvent::VisitRoll
            | TriggerEvent::ClaimedPrize => true,
        }
    }
}
