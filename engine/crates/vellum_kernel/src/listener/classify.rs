//! Classifies each [`TriggerEvent`] by the [`EventKind`] it is indexed under.
//!
//! Both [`super::listens_to`] (which indexes triggers in the game table) and the rules' trigger
//! matcher (`vellum_rules`' `stack::trigger`) match on [`ClassifiedTrigger`], so every
//! [`TriggerEvent`] indexed under a given [`EventKind`] is statically tied to that kind's arm.
//!
//! Implements: none. Groups trigger events by listener kind.

use vellum_card::{
    Ability, Cause, Dealing, DealtTo, Exact, ManaEvent, PlayKind, TriggerEvent, ZoneSet,
};

use super::classified::ClassifiedTrigger;
use crate::event::EventKind;
use crate::rule_changes::RuleKind;

pub use super::groups::{
    AttackTrigger, BlockedTrigger, CastTrigger, DamageTrigger, EntersTrigger, EventlessTrigger,
    StepTrigger, TargetedTrigger, Toward,
};

impl ClassifiedTrigger {
    /// Whether this trigger listens for a coin flip with outcome `won`.
    #[inline]
    pub const fn hears_flip(self, won: bool) -> bool {
        matches!((self, won), (Self::FlipWon, true) | (Self::FlipLost, false))
    }

    /// Classifies `event` under the [`EventKind`] that indexes it, or returns the
    /// [`EventlessTrigger`] kind for triggers invoked directly without an event listener.
    #[inline]
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per event.
    pub const fn classify(event: TriggerEvent) -> Result<Self, EventlessTrigger> {
        Ok(match event {
            TriggerEvent::EntersFrom(zone) => Self::Enters(EntersTrigger::EntersFrom(zone)),
            TriggerEvent::EntersFromOrCastFrom(zone) => {
                Self::Enters(EntersTrigger::EntersFromOrCastFrom(zone))
            }
            TriggerEvent::Enters => Self::Enters(EntersTrigger::Enters),
            TriggerEvent::EntersUntapped => Self::Enters(EntersTrigger::EntersUntapped),
            TriggerEvent::EntersUnplayed => Self::Enters(EntersTrigger::EntersUnplayed),
            TriggerEvent::EntersFromOutsideHand => {
                Self::Enters(EntersTrigger::EntersFromOutsideHand)
            }
            TriggerEvent::EntersCounting(kind) => Self::Enters(EntersTrigger::EntersCounting(kind)),
            TriggerEvent::EntersAttacking => Self::Enters(EntersTrigger::EntersAttacking),
            TriggerEvent::EntersAttached(host) => Self::Enters(EntersTrigger::EntersAttached(host)),
            TriggerEvent::PlaysLand => Self::Enters(EntersTrigger::PlaysLand),
            TriggerEvent::PutOntoBattlefieldBy => {
                Self::Enters(EntersTrigger::PutOntoBattlefieldBy)
            }
            TriggerEvent::Dies
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::HauntedCreatureDies => Self::Dies,
            TriggerEvent::DiesOrExiled => Self::DiesOrExiled,
            TriggerEvent::DiesOrPutIntoCommandZone => Self::DiesOrPutIntoCommandZone,
            TriggerEvent::Leaves => Self::Leaves,
            TriggerEvent::LeavesWithoutDying => Self::LeavesWithoutDying,
            TriggerEvent::ReturnedToHand => Self::ReturnedToHand,
            TriggerEvent::ExiledToCraft => Self::ExiledToCraft,
            TriggerEvent::Attacks => Self::Attack(AttackTrigger::Attacks),
            TriggerEvent::AttacksBattle => Self::Attack(AttackTrigger::AttacksBattle),
            TriggerEvent::Blocks { what: None } => Self::Block,
            TriggerEvent::Blocks { what: Some(what) } => {
                Self::Blocked(BlockedTrigger::Blocks { what })
            }
            TriggerEvent::AbilityTriggers { cause } => match cause {
                Cause::Attacking => Self::Attack(AttackTrigger::AbilityTriggers),
                Cause::Entering => Self::Enters(EntersTrigger::AbilityTriggers),
                Cause::OwnEntry => Self::Enters(EntersTrigger::OwnAbilityTriggers),
                Cause::FinalChapter => Self::Enters(EntersTrigger::FinalChapterTriggers),
            },
            TriggerEvent::PlayerAttacks(declared) => {
                Self::Attack(AttackTrigger::PlayerAttacks(declared))
            }
            TriggerEvent::AttacksWith(declared) => {
                Self::Attack(AttackTrigger::AttacksWith(declared))
            }
            TriggerEvent::AttacksWithOther(filter) => {
                Self::Attack(AttackTrigger::AttacksWithOther(filter))
            }
            TriggerEvent::AttacksWithAtLeast(n, filter) => {
                Self::Attack(AttackTrigger::AttacksWithAtLeast(n, filter))
            }
            // A source deals one player one amount at one time, so the damage event to that player
            // has all of it. Any other number is of all that the source deals.
            TriggerEvent::DealsDamage {
                at_least: Some(_),
                to:
                    DealtTo::Anything
                    | DealtTo::PlayerOrPlaneswalker
                    | DealtTo::PlayerOrBattle
                    | DealtTo::Permanent(_)
                    | DealtTo::SoleTarget(_),
                ..
            }
            // The damage that some one permanent or player is dealt, once all of it is.
            | TriggerEvent::Exactly(Exact::DamageToAny(_)) => Self::DealsTotal,
            // So too the damage a player is dealt that is exactly a number.
            TriggerEvent::Exactly(Exact::DamageToPlayer(_)) => {
                Self::Damage(DamageTrigger::Source {
                    dealing: Dealing::Any,
                    to: Toward::Player,
                })
            }
            TriggerEvent::Exactly(Exact::DamageToEach(_)) => {
                Self::Damage(DamageTrigger::Source {
                    dealing: Dealing::Any,
                    to: Toward::Each,
                })
            }
            TriggerEvent::Exactly(Exact::LifeLostToEffect { by, n }) => {
                Self::LifeLostToEffect { by, n }
            }
            TriggerEvent::ExiledFromLibrary { by } => Self::ExiledFromLibrary { by },
            TriggerEvent::ExiledFromHandOrByYou => Self::ExiledFromHandOrByYou,
            TriggerEvent::DealsDamage { dealing, to, .. } => Self::Damage(DamageTrigger::Source {
                dealing,
                to: Toward::of(to),
            }),
            TriggerEvent::TurnedFaceUp => Self::TurnedFaceUp,
            TriggerEvent::Step(step) => Self::Step(StepTrigger::Step(step)),
            TriggerEvent::FirstStep(step) => Self::Step(StepTrigger::FirstStep(step)),
            TriggerEvent::MainPhase => Self::Step(StepTrigger::MainPhase),
            TriggerEvent::CreatesTokens | TriggerEvent::CreatesTokenEach => Self::Tokens,
            TriggerEvent::Casts => Self::Cast(CastTrigger::Casts),
            TriggerEvent::CastsFrom(zone) => Self::Cast(CastTrigger::CastsFrom(zone)),
            TriggerEvent::CastUsingTeamwork => Self::Cast(CastTrigger::UsingTeamwork),
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::Card,
            } => Self::PlaysFrom {
                zones: from,
                cards_only: true,
            },
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::LandOrSpell,
            } => Self::PlaysFrom {
                zones: from,
                cards_only: false,
            },
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::Spell,
            } => Self::Cast(CastTrigger::CastsFromAmong(from)),
            TriggerEvent::Discards => Self::Discard,
            TriggerEvent::PutIntoGraveyard { from } => Self::PutIntoGraveyard {
                from: match from {
                    Some(zone) => ZoneSet::of(zone),
                    None => ZoneSet::ALL,
                },
            },
            TriggerEvent::PutIntoGraveyardFrom(from) => Self::PutIntoGraveyard { from },
            TriggerEvent::LeavesGraveyard => Self::LeavesGraveyard { to_hand: false },
            TriggerEvent::ReturnedFromGraveyardToHand => Self::LeavesGraveyard { to_hand: true },
            TriggerEvent::PutIntoExile { from }
            | TriggerEvent::PermanentOrCardPutIntoExile { from } => Self::PutIntoExile { from },
            TriggerEvent::Draws(draws) => Self::Draw(draws),
            TriggerEvent::RolledDice => Self::RolledDice,
            TriggerEvent::DiceKept => Self::DiceKept,
            TriggerEvent::WinsCoinFlip => Self::FlipWon,
            TriggerEvent::LosesCoinFlip => Self::FlipLost,
            TriggerEvent::RolledNatural(n) => Self::RolledNatural(n),
            TriggerEvent::NaturalMaximum => Self::NaturalMaximum,
            TriggerEvent::RolledAtLeast(n) => Self::RolledAtLeast(n),
            TriggerEvent::RolledValue(n) => Self::RolledValue(n),
            TriggerEvent::RolledDieInRange { min, max } => Self::RolledDieInRange { min, max },
            TriggerEvent::RolledNthDie(n) => Self::RolledNthDie(n),
            TriggerEvent::RollsDie => Self::RollsDie,
            TriggerEvent::State(condition) => Self::State(condition),
            TriggerEvent::PermanentState { filter, condition } => {
                Self::PermanentState { filter, condition }
            }
            TriggerEvent::DestroyedByOpponentSpellOrAbility => Self::DestroyedByOpponent,
            TriggerEvent::Destroyed => Self::Destroyed,
            TriggerEvent::PutIntoGraveyardByOpponent => Self::PutIntoGraveyardByOpponent,
            TriggerEvent::PutIntoLibrary => Self::PutIntoLibrary,
            TriggerEvent::PutIntoCommandZone => Self::PutIntoCommandZone,
            TriggerEvent::MillsBatch => Self::MillsBatch,
            TriggerEvent::VotingFinished => Self::VotingFinished,
            TriggerEvent::OpenedAttraction => Self::OpenedAttraction,
            TriggerEvent::Visited => Self::Visited,
            TriggerEvent::VisitRoll => Self::VisitRoll,
            TriggerEvent::ClaimedPrize => Self::ClaimedPrize,
            TriggerEvent::BecomesTarget => Self::Targeted(TargetedTrigger::BecomesTarget),
            TriggerEvent::BecomesTargetOfSpell => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpell)
            }
            TriggerEvent::BecomesTargetOfSpellPermanent => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellPermanent)
            }
            TriggerEvent::BecomesTargetOfSpellOf(filter) => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellOf(filter))
            }
            TriggerEvent::BecomesTargetOfSpellPermanentOf(filter) => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellPermanentOf(filter))
            }
            TriggerEvent::BecomesTargetOfAbilityOf(filter) => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfAbilityOf(filter))
            }
            TriggerEvent::BecomeTargetOfActivatedAbility => {
                Self::Targeted(TargetedTrigger::BecomeTargetOfActivatedAbility)
            }
            TriggerEvent::AbilityTargetingOnly => {
                Self::Targeted(TargetedTrigger::AbilityTargetingOnly)
            }
            TriggerEvent::PhasesIn => Self::PhasesIn,
            TriggerEvent::PhasesOut => Self::PhasesOut,
            TriggerEvent::BecomesRenowned => Self::BecomesRenowned,
            TriggerEvent::Fights => Self::Fights,
            TriggerEvent::BecomesTargetOfSpellOrAbility => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfSpellOrAbility)
            }
            TriggerEvent::YouBecomeTargetOfSpellOrAbility => {
                Self::YouTargeted { spell_only: false }
            }
            TriggerEvent::YouBecomeTargetOfSpell => Self::YouTargeted { spell_only: true },
            TriggerEvent::PutOntoStack => Self::PutOntoStack,
            TriggerEvent::ChoosesTargets => Self::ChoosesTargets,
            TriggerEvent::BecomesTargetOfBackupAbility => {
                Self::Targeted(TargetedTrigger::BecomesTargetOfBackupAbility)
            }
            TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility => {
                Self::Targeted(TargetedTrigger::PlayerOrPermanentOfAbility)
            }
            TriggerEvent::ClassLevel(level) => Self::ClassLevel(level),
            TriggerEvent::BecomesMonstrous => Self::BecomesMonstrous,
            TriggerEvent::BecomesPlotted => Self::BecomesPlotted,
            TriggerEvent::DiscardedByOpponent => Self::DiscardedByOpponent,
            TriggerEvent::Chapter { first, last } => Self::Chapter { first, last },
            TriggerEvent::FinalSagaChapterResolves => Self::FinalSagaChapter,
            TriggerEvent::Mutates => Self::Mutated,
            TriggerEvent::Takes(designation) => Self::DesignationTaken(designation),
            TriggerEvent::CombatDamageBatch => Self::CombatDamageBatch { battles: false },
            TriggerEvent::CombatDamageBatchOrBattle => Self::CombatDamageBatch { battles: true },
            TriggerEvent::CombatDamageToPlayersTogether(_) => Self::CombatDamageToPlayersTogether,
            TriggerEvent::OpponentsHitTogether => Self::OpponentsHitTogether,
            TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn => {
                return Err(EventlessTrigger::RevealFirstDraw);
            }
            TriggerEvent::DrawsChosenName => return Err(EventlessTrigger::DrawsChosenName),
            TriggerEvent::Miracle => return Err(EventlessTrigger::Miracle),
            TriggerEvent::PutIntoGraveyardByResolving => {
                return Err(EventlessTrigger::PutIntoGraveyardByResolving);
            }
            TriggerEvent::Reflexive => return Err(EventlessTrigger::Reflexive),
            TriggerEvent::ReturnedByThis => return Err(EventlessTrigger::ReturnedByThis),
            TriggerEvent::CumulativeUpkeepPaid | TriggerEvent::CumulativeUpkeepUnpaid => {
                return Err(EventlessTrigger::CumulativeUpkeep);
            }
            TriggerEvent::PaidAction => return Err(EventlessTrigger::PaidAction),
            TriggerEvent::Room(_) => return Err(EventlessTrigger::Room),
            TriggerEvent::BecomesBlocked { by } => {
                Self::Blocked(BlockedTrigger::BecomesBlocked { by })
            }
            TriggerEvent::BlocksOrBecomesBlocked { by } => {
                Self::Blocked(BlockedTrigger::BlocksOrBecomesBlocked { by })
            }
            TriggerEvent::BlocksOrBecomesBlockedOnce => {
                Self::Blocked(BlockedTrigger::BlocksOrBecomesBlockedOnce)
            }
            TriggerEvent::BecomesBlockedByAtLeast(n) => {
                Self::Blocked(BlockedTrigger::BecomesBlockedByAtLeast(n))
            }
            TriggerEvent::AttacksAndIsntBlocked => Self::Blocked(BlockedTrigger::Unblocked),
            TriggerEvent::LastCounterRemoved(kind) => Self::LastCounterRemoved(kind),
            TriggerEvent::CountersRemoved(kind) => Self::CountersRemoved(kind),
            TriggerEvent::IsDealtDamage { to, dealing } => Self::DealtDamage { to, dealing },
            TriggerEvent::IsDealtDamageAtLeast(n) => Self::DealtDamageAtLeast(n),
            TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_) => Self::Exploits,
            TriggerEvent::PlaysExiledWithThis => Self::PlaysExiledWithThis,
            TriggerEvent::PlaysThisWay => Self::PlaysThisWay,
            TriggerEvent::Trains => Self::Trains,
            TriggerEvent::Evolves => Self::Evolves,
            TriggerEvent::Mentors => Self::Mentors,
            TriggerEvent::BecomesTapped => Self::Tapped,
            TriggerEvent::BecomesTappedNotAttacking => Self::TappedNotAttacking,
            TriggerEvent::Taps => Self::Taps,
            TriggerEvent::DealtExcessNoncombatDamage => Self::ExcessDamage { combat_too: false },
            TriggerEvent::DealtExcessDamage => Self::ExcessDamage { combat_too: true },
            TriggerEvent::DamagePreventedTo(players) => Self::DamagePrevented(players),
            TriggerEvent::BecomesUntapped => Self::Untapped,
            TriggerEvent::BecomesUnattached => Self::BecomesUnattached,
            TriggerEvent::UntapsInUntapStep => Self::UntappedInStep,
            TriggerEvent::Sacrifices | TriggerEvent::SacrificedWhileCasting(_) => Self::Sacrificed,
            TriggerEvent::CommitsCrime => Self::Crime,
            TriggerEvent::RingTempts => Self::RingTempted,
            TriggerEvent::ChoosesRingBearer => Self::RingBearerChosen,
            TriggerEvent::CastsOrCopies => Self::CastOrCopy,
            TriggerEvent::Copies => Self::Copy,
            TriggerEvent::GainsLife => Self::LifeGained,
            TriggerEvent::GainsLifeFromSpell(filter) => Self::LifeGainedFromSpell(filter),
            TriggerEvent::GetsCounters(kind) => Self::CountersGotten(kind),
            TriggerEvent::LosesLife => Self::LifeLost,
            TriggerEvent::LosesExactLife(n) => Self::LifeLostExactly(n),
            TriggerEvent::OpponentsLostLifeTogether => Self::OpponentsLostLifeTogether,
            TriggerEvent::PlayerLoses => Self::PlayerLost,
            TriggerEvent::CountersPut(kind) | TriggerEvent::CountersPutOnAny(kind) => {
                Self::CountersPut(kind)
            }
            TriggerEvent::CounterThreshold { kind, threshold } => {
                Self::CounterThreshold { kind, threshold }
            }
            TriggerEvent::CountersPutAnywhere => Self::CountersPutAnywhere,
            TriggerEvent::Transforms => Self::Transformed,
            TriggerEvent::UnlocksDoor => Self::DoorUnlocked { fully: false },
            TriggerEvent::FullyUnlocksRoom => Self::DoorUnlocked { fully: true },
            TriggerEvent::EntersOrTransformsInto => Self::Enters(EntersTrigger::EntersOrTransforms),
            TriggerEvent::EntersTransformed => Self::Enters(EntersTrigger::EntersTransformed),
            TriggerEvent::Cycles => Self::Cycled,
            TriggerEvent::Acts(acts) => Self::Acted(acts),
            TriggerEvent::Mana(ManaEvent::Expends(n)) => Self::Expended(n),
            TriggerEvent::Mana(ManaEvent::PaidFromSubtype(from)) => Self::PaidFrom(from),
            TriggerEvent::Mana(ManaEvent::ActivatesSpending(n)) => Self::ActivatedSpending(n),
            TriggerEvent::Mana(ManaEvent::TappedForMana) => Self::TappedForMana,
            TriggerEvent::Mana(ManaEvent::AbilityResolves) => Self::ManaAbilityResolved,
            TriggerEvent::ControlChanges { from } => Self::ControlChanged { from },
            TriggerEvent::BecomesAttached {
                to,
                no_greater_mana_value,
            } => Self::BecomesAttached {
                to,
                no_greater_mana_value,
            },
        })
    }

    /// [`ClassifiedTrigger::classify`] of a trigger's event, told apart by whether it says "one
    /// or more", where that is another kind of event.
    #[inline]
    pub const fn of(trigger: &vellum_card::Trigger) -> Result<Self, EventlessTrigger> {
        match Self::classify(trigger.event) {
            Ok(Self::Discard) if trigger.batched => Ok(Self::DiscardBatch),
            Ok(Self::DiscardedByOpponent) if trigger.batched => Ok(Self::DiscardedByOpponentBatch),
            Ok(Self::Tapped) if trigger.batched => Ok(Self::TappedTogether),
            classified => classified,
        }
    }

    /// The [`EventKind`] this classified trigger is indexed under.
    #[inline]
    #[allow(clippy::too_many_lines)] // One exhaustive match, an arm per kind of event.
    pub const fn kind(&self) -> EventKind {
        match self {
            Self::Enters(_) => EventKind::Enters,
            Self::Attack(_) => EventKind::Attack,
            Self::Block => EventKind::Block,
            Self::Damage(_) => EventKind::Damage,
            Self::DealsTotal => EventKind::DealtTotal,
            Self::Step(_) => EventKind::Step,
            Self::Tokens => EventKind::Tokens,
            Self::Cast(_) => EventKind::Cast,
            Self::Discard => EventKind::Discard,
            Self::DiscardBatch | Self::DiscardedByOpponentBatch => EventKind::DiscardBatch,
            // See CR 603.6c: "Leaves-the-battlefield abilities trigger when a permanent
            // moves from the battlefield to another zone". When the battlefield is the only
            // possible origin, the ability looks back as the permanent dies (see CR 603.10a).
            Self::Dies
            | Self::PutIntoGraveyard {
                from: ZoneSet::BATTLEFIELD,
            } => EventKind::Dies,
            Self::PutIntoGraveyard { .. } => EventKind::PutIntoGraveyard,
            Self::LeavesGraveyard { .. } => EventKind::LeavesGraveyard,
            Self::PutIntoExile { .. }
            | Self::ExiledFromLibrary { .. }
            | Self::ExiledFromHandOrByYou => EventKind::PutIntoExile,
            Self::Draw(_) => EventKind::Draw,
            Self::Targeted(_)
            | Self::YouTargeted { .. }
            | Self::PutOntoStack
            | Self::ChoosesTargets => EventKind::Targeted,
            Self::Mutated => EventKind::Mutated,
            Self::TurnedFaceUp => EventKind::TurnedFaceUp,
            Self::ClassLevel(_) => EventKind::ClassLevel,
            Self::BecomesMonstrous => EventKind::BecomesMonstrous,
            Self::BecomesPlotted => EventKind::BecomesPlotted,
            Self::DiscardedByOpponent => EventKind::DiscardedByOpponent,
            Self::FinalSagaChapter => EventKind::FinalSagaChapter,
            Self::PhasesIn | Self::PhasesOut => EventKind::PhasesIn,
            Self::BecomesRenowned => EventKind::BecomesRenowned,
            Self::Fights => EventKind::Fights,
            Self::DestroyedByOpponent | Self::Destroyed | Self::PutIntoGraveyardByOpponent => {
                EventKind::DestroyedByOpponent
            }
            Self::PutIntoLibrary | Self::PutIntoCommandZone => EventKind::PutIntoLibrary,
            Self::DesignationTaken(_) => EventKind::DesignationTaken,
            Self::CombatDamageBatch { .. }
            | Self::CombatDamageToPlayersTogether
            | Self::OpponentsHitTogether => EventKind::CombatDamageBatch,
            Self::Leaves
            | Self::DiesOrExiled
            | Self::DiesOrPutIntoCommandZone
            | Self::LeavesWithoutDying
            | Self::ReturnedToHand => EventKind::Leaves,
            Self::ExiledToCraft => EventKind::ExiledToCraft,
            Self::State(_) | Self::PermanentState { .. } => EventKind::State,
            Self::Chapter { .. } => EventKind::Chapter,
            Self::Blocked(_) => EventKind::Blocked,
            Self::LastCounterRemoved(_) | Self::CountersRemoved(_) => EventKind::CountersRemoved,
            Self::DealtDamage { .. } | Self::DealtDamageAtLeast(_) => EventKind::DealtDamage,
            Self::Exploits | Self::Sacrificed => EventKind::Sacrificed,
            Self::Tapped | Self::TappedNotAttacking | Self::Taps => EventKind::Tapped,
            Self::TappedTogether => EventKind::TappedTogether,
            Self::ExcessDamage { .. } | Self::DamagePrevented(_) => EventKind::ExcessDamage,
            Self::Untapped => EventKind::Untapped,
            Self::UntappedInStep => EventKind::UntappedInStep,
            Self::Crime => EventKind::Crime,
            Self::RingTempted | Self::RingBearerChosen => EventKind::RingTempted,
            Self::RolledDice
            | Self::DiceKept
            | Self::RolledNatural(_)
            | Self::NaturalMaximum
            | Self::RolledValue(_)
            | Self::RolledDieInRange { .. }
            | Self::RolledNthDie(_)
            | Self::RollsDie
            | Self::RolledAtLeast(_) => EventKind::DieRolled,
            Self::FlipWon | Self::FlipLost => EventKind::FlipWon,
            Self::CastOrCopy | Self::Copy => EventKind::SpellCopied,
            Self::PlaysFrom { .. } | Self::PlaysExiledWithThis | Self::PlaysThisWay => {
                EventKind::Played
            }
            Self::LifeGained | Self::LifeGainedFromSpell(_) => EventKind::LifeGained,
            Self::CountersGotten(_) => EventKind::PlayerCounters,
            Self::LifeLost => EventKind::LifeLost,
            Self::LifeLostExactly(_)
            | Self::LifeLostToEffect { .. }
            | Self::OpponentsLostLifeTogether => EventKind::LifeLostExactly,
            Self::PlayerLost => EventKind::PlayerLost,
            Self::CountersPut(_)
            | Self::CounterThreshold { .. }
            | Self::CountersPutAnywhere
            | Self::Trains
            | Self::Evolves
            | Self::Mentors => EventKind::CountersPut,
            Self::Transformed => EventKind::Transformed,
            Self::DoorUnlocked { .. } => EventKind::DoorUnlocked,
            Self::Cycled => EventKind::Cycled,
            Self::Acted(_)
            | Self::Expended(_)
            | Self::PaidFrom(_)
            | Self::ActivatedSpending(_)
            | Self::MillsBatch
            | Self::VotingFinished
            | Self::OpenedAttraction
            | Self::Visited
            | Self::VisitRoll
            | Self::ClaimedPrize => EventKind::Acted,
            Self::TappedForMana => EventKind::TappedForMana,
            Self::ManaAbilityResolved => EventKind::ManaAbilityResolved,
            Self::ControlChanged { .. } => EventKind::ControlChanged,
            Self::BecomesAttached { .. } => EventKind::BecomesAttached,
            Self::BecomesUnattached => EventKind::BecomesUnattached,
        }
    }
}

/// Whether `ability` is a static ability that only has triggered abilities trigger again, as
/// The Masamune gives the equipped creature. The rules find it among the abilities a permanent
/// has as an ability triggers (the rules' `makers`).
pub(super) fn triggers_again(ability: &Ability) -> bool {
    (ability.rule()).is_some_and(|rule| matches!(RuleKind::of(rule), Ok(RuleKind::TriggersAgain)))
        && ability.layer().is_none()
        && ability.replacement().is_none()
}
