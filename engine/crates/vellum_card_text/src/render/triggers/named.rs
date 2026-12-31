//! What an ability calls the object its trigger is about ([`Ctx::triggered_noun`]): "that creature",
//! "it", "that spell".

use super::super::Ctx;
use super::super::filters::Kind;
use super::damage;
use crate::trigger::{DamageTaker, ManaEvent, PlayKind, Subject, Trigger, TriggerEvent};

impl Ctx {
    /// The noun the trigger's event gives what it is about, before [`Ctx::triggered_on`]
    /// decides whether "it" will do.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per event.
    pub(in crate::render) fn triggered_noun(&self) -> String {
        let Some(trigger) = self.trigger else {
            // "That land", what a replacement keeps from being destroyed.
            let said = self.attached_said.as_ref();
            return said.map_or_else(|| "it".to_owned(), |noun| format!("that {noun}"));
        };
        if super::super::acts::casts_or_activates(trigger) {
            return "that spell or ability".to_owned();
        }
        match trigger.event {
            // "When this creature becomes the target of a spell or ability, sacrifice it."
            // So too "... attacks and isn't blocked, it gets +2/+0 until end of combat."
            TriggerEvent::BecomesTarget | TriggerEvent::AttacksAndIsntBlocked
                if matches!(trigger.subject, Subject::This)
                    || trigger.delayed && trigger.event == TriggerEvent::AttacksAndIsntBlocked =>
            {
                "it"
            }
            // "Whenever a creature attacks this turn, put a +1/+1 counter on it."
            TriggerEvent::Attacks
                if trigger.delayed || matches!(trigger.subject, Subject::AttackingYouOrYourPlaneswalkers) =>
            {
                "it"
            }
            // "When enchanted creature is dealt damage, destroy it."
            TriggerEvent::IsDealtDamage { .. } | TriggerEvent::IsDealtDamageAtLeast(_)
                if matches!(trigger.subject, Subject::AttachedTo) =>
            {
                "it"
            }
            TriggerEvent::AbilityTriggers { .. }
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::AbilityTargetingOnly
            // "Copy that ability": the one a player activated.
            | TriggerEvent::Mana(ManaEvent::ActivatesSpending(_)) => "that ability",
            TriggerEvent::Enters if self.names_equipment(trigger.subject) => "that Equipment",
            TriggerEvent::Casts if trigger.this_turn && !self.names_that_spell() => "it",
            TriggerEvent::Discards
            | TriggerEvent::DiscardedByOpponent
            | TriggerEvent::Draws(_)
            | TriggerEvent::RolledDice
            | TriggerEvent::DiceKept
            | TriggerEvent::NaturalMaximum
            | TriggerEvent::WinsCoinFlip
            | TriggerEvent::LosesCoinFlip
            | TriggerEvent::CumulativeUpkeepPaid
            | TriggerEvent::CumulativeUpkeepUnpaid
            | TriggerEvent::PaidAction
            | TriggerEvent::RolledNatural(_)
            | TriggerEvent::RolledValue(_)
            | TriggerEvent::RolledDieInRange { .. }
            | TriggerEvent::RolledNthDie(_)
            | TriggerEvent::RollsDie
            | TriggerEvent::RolledAtLeast(_)
            | TriggerEvent::PutIntoGraveyard { .. } | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::ReturnedFromGraveyardToHand
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::PutIntoExile { .. }
            | TriggerEvent::PermanentOrCardPutIntoExile { .. }
            | TriggerEvent::ExiledFromLibrary { .. }
            | TriggerEvent::ExiledFromHandOrByYou
            | TriggerEvent::PutIntoGraveyardByOpponent
            | TriggerEvent::PutIntoLibrary
            | TriggerEvent::PutIntoCommandZone
            | TriggerEvent::MillsBatch
            | TriggerEvent::VotingFinished
            | TriggerEvent::OpenedAttraction
            | TriggerEvent::Visited
            | TriggerEvent::VisitRoll
            | TriggerEvent::ClaimedPrize
            | TriggerEvent::DrawsChosenName
            | TriggerEvent::Cycles
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::PlaysThisWay
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::PlaysFrom { kind: PlayKind::Card | PlayKind::LandOrSpell, .. }
            | TriggerEvent::DiesOrExiled
            // "When you do, exile that card": the card a permanent entered as a copy of.
            | TriggerEvent::Reflexive => "that card",
            TriggerEvent::Casts
            | TriggerEvent::CastsFrom(_)
            | TriggerEvent::CastUsingTeamwork
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::Copies
            | TriggerEvent::PlaysFrom { kind: PlayKind::Spell, .. }
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellOf(_)
            | TriggerEvent::YouBecomeTargetOfSpell => "that spell",
            TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility => "that spell or ability",
            TriggerEvent::CreatesTokens => "those tokens",
            TriggerEvent::CreatesTokenEach => "that token",
            TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_) => "the exploited creature",
            TriggerEvent::PlaysLand => "that land",
            TriggerEvent::BecomesAttached { to, .. } | TriggerEvent::EntersAttached(to)
                if super::super::enchanted_type(*to) == Some(crate::Types::CREATURE) =>
            {
                "that creature"
            }
            // "Whenever a nontoken creature leaves the battlefield, ... that creature."
            TriggerEvent::Leaves
                if matches!(trigger.subject, Subject::A(filter)
                    if filter.requires(crate::Filter::Types(crate::Types::CREATURE))) =>
            {
                "that creature"
            }
            TriggerEvent::Leaves
            | TriggerEvent::Exactly(crate::Exact::DamageToEach(_))
            | TriggerEvent::BecomesAttached { .. }
            | TriggerEvent::EntersAttached(_)
            | TriggerEvent::ControlChanges { .. }
            | TriggerEvent::LeavesWithoutDying
            | TriggerEvent::ReturnedToHand
            | TriggerEvent::ExiledToCraft
            | TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::Taps
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::BecomesUnattached
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::Sacrifices
            | TriggerEvent::SacrificedWhileCasting(_)
            | TriggerEvent::ClassLevel(_)
            | TriggerEvent::Chapter { .. }
            | TriggerEvent::DestroyedByOpponentSpellOrAbility
            | TriggerEvent::Destroyed
            | TriggerEvent::PermanentState { .. }
            | TriggerEvent::FinalSagaChapterResolves => "that permanent",
            TriggerEvent::Trains
            | TriggerEvent::Evolves
            | TriggerEvent::Mentors
            | TriggerEvent::BecomesTargetOfAbilityOf(_)
            | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility
            | TriggerEvent::BecomeTargetOfActivatedAbility
            | TriggerEvent::Enters
            | TriggerEvent::EntersFrom(_)
            | TriggerEvent::EntersFromOrCastFrom(_)
            | TriggerEvent::PutOntoBattlefieldBy
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersUnplayed
            | TriggerEvent::EntersFromOutsideHand
            | TriggerEvent::EntersCounting(_)
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::DiesOrPutIntoCommandZone
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::AttacksWith(_)
            | TriggerEvent::AttacksWithOther(_)
            | TriggerEvent::AttacksWithAtLeast(..)
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::Blocks { .. }
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(_)
            | TriggerEvent::Mutates
            | TriggerEvent::PlayerAttacks(_)
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::BecomesRenowned
            | TriggerEvent::Fights
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::IsDealtDamageAtLeast(_)
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::Permanent,
                ..
            }
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::PermanentBySource,
                dealing: crate::Dealing::Combat,
            } => "that creature",
            TriggerEvent::BecomesBlocked { by: Some(_) } if !trigger.batched => "that creature",
            TriggerEvent::IsDealtDamage {
                to:
                    DamageTaker::PermanentBySource
                    | DamageTaker::PlayerOrPermanentBySource
                    | DamageTaker::PlayersByController,
                ..
            }
            | TriggerEvent::Exactly(_) => "that source",
            TriggerEvent::Step(_)
            | TriggerEvent::FirstStep(_)
            | TriggerEvent::MainPhase
            | TriggerEvent::Takes(_)
            | TriggerEvent::GainsLife
            | TriggerEvent::GainsLifeFromSpell(_)
            | TriggerEvent::LosesLife
            | TriggerEvent::DamagePreventedTo(_)
            | TriggerEvent::LosesExactLife(_)
            | TriggerEvent::OpponentsLostLifeTogether
            | TriggerEvent::PlayerLoses
            | TriggerEvent::GetsCounters(_)
            | TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn
            | TriggerEvent::Miracle
            | TriggerEvent::HauntedCreatureDies
            | TriggerEvent::PutIntoGraveyardByResolving
            | TriggerEvent::Room(_)
            | TriggerEvent::ReturnedByThis
            | TriggerEvent::LastCounterRemoved(_)
            | TriggerEvent::CountersRemoved(_)
            | TriggerEvent::State(_)
            | TriggerEvent::CommitsCrime
            | TriggerEvent::RingTempts
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::Mana(
                ManaEvent::Expends(_)
                | ManaEvent::PaidFromSubtype(_)
                | ManaEvent::TappedForMana
                | ManaEvent::AbilityResolves,
            )
            // "Whenever one or more counters are put on this creature, tap it."
            | TriggerEvent::CountersPut(_)
            | TriggerEvent::CountersPutOnAny(_)
            | TriggerEvent::CounterThreshold { .. }
            | TriggerEvent::CountersPutAnywhere
            // "Whenever a creature deals damage to you, destroy it": the source.
            | TriggerEvent::IsDealtDamage { .. }
            // "Whenever this creature becomes blocked, it gets +1/+1": the attacker itself.
            | TriggerEvent::BecomesBlocked { .. }
            | TriggerEvent::BecomesBlockedByAtLeast(_)
            // "Whenever this or another Spirit becomes the target of a spell, it phases out."
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::PhasesIn
            | TriggerEvent::PhasesOut
            // "Whenever a spell or ability is put onto the stack, if it has a single target".
            | TriggerEvent::PutOntoStack
            | TriggerEvent::ChoosesTargets => "it",
            TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::CombatDamageToPlayersTogether(_)
            | TriggerEvent::OpponentsHitTogether
            | TriggerEvent::BlocksOrBecomesBlockedOnce => "those creatures",
            TriggerEvent::Acts(acts) => super::super::acts::act_object(acts, trigger.subject),
            TriggerEvent::DealsDamage { to, .. } => damage::damaged(to),
        }
        .to_owned()
    }

    /// The kind of spell that a cast's number counts ([`crate::CastNumber::counts_matching`]):
    /// "noncreature spell".
    pub(super) fn counted_spell(&mut self, trigger: &Trigger) -> String {
        if let Subject::A(filter) = trigger.subject {
            self.noun(filter, Kind::Spell).singular(Kind::Spell)
        } else {
            "spell".to_owned()
        }
    }
}
