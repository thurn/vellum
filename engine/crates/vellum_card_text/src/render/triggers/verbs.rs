//! The verb phrase of an object's trigger event: "enters", "dies", "attacks", "deals combat
//! damage to a player".

use super::{Ctx, Kind, damage, objects};
use crate::Duration;
use crate::effect::Players;
use crate::render::filters::{self, need_not_be_creature};
use crate::render::words::number;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Ctx {
    /// Whether `trigger` refers to this permanent by a paired name ("Aang and Katara"), which
    /// takes plural verbs ("enter", "attack"). Names followed by a singular epithet
    /// ("Aragorn and Arwen, Wed") keep singular verbs.
    fn paired_this(&self, trigger: &Trigger) -> bool {
        matches!(trigger.subject, Subject::This)
            && self.this != crate::render::THIS_CREATURE
            && self.this != "this permanent"
            && self.this != "this token"
            && self.this.contains(" and ")
            && self.face.is_none_or(|face| !face.name.contains(", "))
    }

    /// What happens to the object: "enters", "dies", "attacks", "deals combat damage to a player".
    pub(in crate::render) fn event_verb(&mut self, trigger: &Trigger) -> String {
        match trigger.event {
            TriggerEvent::Enters if trigger.batched || self.paired_this(trigger) => {
                "enter".to_owned()
            }
            TriggerEvent::Enters => "enters".to_owned(),
            TriggerEvent::EntersFrom(zone) => {
                let place = filters::zone_name(zone);
                if zone == crate::Zone::Exile {
                    format!("enters from {place}")
                } else if trigger.whose != Players::EachPlayer {
                    format!("enters from {} {place}", self.possessive(trigger.whose))
                } else {
                    format!("enters from a {place}")
                }
            }
            TriggerEvent::EntersFromOrCastFrom(zone) => {
                let named = (self.ability).is_some_and(|ability| ability.names_entrants());
                // "Or you cast it from a graveyard".
                let caster = (trigger.whose != Players::EachPlayer)
                    .then(|| self.trigger_player(trigger.whose).0);
                objects::enters_from_or_cast_from(zone, trigger.batched, named, caster.as_deref())
            }
            TriggerEvent::EntersUntapped => "enters untapped".to_owned(),
            TriggerEvent::EntersUnplayed if trigger.batched => {
                "enter without being played".to_owned()
            }
            TriggerEvent::EntersUnplayed => "enters without being played".to_owned(),
            TriggerEvent::EntersFromOutsideHand => {
                "enters from anywhere other than your hand".to_owned()
            }
            TriggerEvent::EntersCounting(kind) => filters::enters_counting(kind),
            TriggerEvent::EntersAttacking => "enters attacking".to_owned(),
            TriggerEvent::Dies
                if matches!(trigger.subject, Subject::This)
                    && (self.granted_to_any_permanent
                        || (self.face)
                            .is_some_and(|face| !face.types.contains(crate::Types::CREATURE))
                            && self.this != crate::render::THIS_CREATURE
                            && self.this != "this token") =>
            {
                "is put into a graveyard from the battlefield".to_owned()
            }
            TriggerEvent::Dies if self.host_is_put_into_graveyard(trigger) => {
                "is put into a graveyard".to_owned()
            }
            // "Whenever another creature or artifact you control is put into a graveyard from
            // the battlefield": "dies" is said of creatures and planeswalkers only (see CR
            // 700.4).
            TriggerEvent::Dies
                if !trigger.batched
                    && matches!(
                        trigger.subject,
                        Subject::A(filter) | Subject::Another(filter)
                            // "Another permanent you control" names no type at all.
                            if matches!(filter, crate::Filter::Whose(_))
                                || need_not_be_creature(&filter)
                                    && !objects::creature_or_planeswalker(&filter)
                    ) =>
            {
                "is put into a graveyard from the battlefield".to_owned()
            }
            TriggerEvent::DiesTotalingPower => "die".to_owned(),
            TriggerEvent::Dies if trigger.batched => "die".to_owned(),
            TriggerEvent::Dies
                if matches!(trigger.subject, Subject::Carried(_))
                    && trigger.whose != Players::EachPlayer =>
            {
                format!("dies under {} control", self.possessive(trigger.whose))
            }
            TriggerEvent::Dies | TriggerEvent::HauntedCreatureDies => "dies".to_owned(),
            TriggerEvent::DiesOrExiled if trigger.batched => "die or are put into exile".to_owned(),
            TriggerEvent::DiesOrExiled => self.dies_or_exiled(trigger),
            TriggerEvent::DiesOrPutIntoCommandZone => {
                "dies or is put into the command zone".to_owned()
            }
            TriggerEvent::Leaves if trigger.batched => "leave the battlefield".to_owned(),
            TriggerEvent::Leaves => "leaves the battlefield".to_owned(),
            TriggerEvent::LeavesWithoutDying if trigger.batched => {
                "leave the battlefield without dying".to_owned()
            }
            TriggerEvent::LeavesWithoutDying => "leaves the battlefield without dying".to_owned(),
            TriggerEvent::ReturnedToHand if trigger.batched => "are returned to hand".to_owned(),
            TriggerEvent::ReturnedToHand => "is returned to hand".to_owned(),
            TriggerEvent::ExiledToCraft => {
                "is exiled from the battlefield while you're activating a craft ability".to_owned()
            }
            TriggerEvent::Attacks
                if matches!(trigger.subject, Subject::AttackingYouOrYourPlaneswalkers) =>
            {
                "attacks you or a planeswalker you control".to_owned()
            }
            // "If no other creatures are attacking that player" and "if no opponent has more life
            // than that player" speak of "a player", who can only be an opponent.
            TriggerEvent::Attacks
                if trigger.whose == Players::EachOpponent
                    && self.ability.is_some_and(|ability| {
                        matches!(
                            ability.condition(),
                            Some(
                                crate::Condition::AttackingThatPlayerAlone(_)
                                    | crate::Condition::DefenderAtMaxOpponentLife
                            )
                        )
                    }) =>
            {
                "attacks a player".to_owned()
            }
            // Any player's creature may attack: "whenever a creature attacks one of your opponents".
            TriggerEvent::Attacks
                if trigger.whose == Players::EachOpponent
                    && matches!(
                        trigger.subject,
                        Subject::A(filter) | Subject::Carried(filter)
                            if any_players_creature(&filter) || filter == crate::Filter::Any
                    ) =>
            {
                "attacks one of your opponents".to_owned()
            }
            TriggerEvent::Attacks if trigger.whose == Players::EachOpponent => {
                "attacks an opponent".to_owned()
            }
            TriggerEvent::Attacks if trigger.whose != Players::EachPlayer => {
                format!("attacks {}", self.player(trigger.whose))
            }
            TriggerEvent::Attacks if self.paired_this(trigger) => "attack".to_owned(),
            TriggerEvent::Attacks => "attacks".to_owned(),
            TriggerEvent::AttacksBattle => "attacks a battle".to_owned(),
            TriggerEvent::AttacksWith(declared) => Self::attacks_with_verb(declared),
            TriggerEvent::AttacksWithOther(filter) => self.attacks_with_other_verb(filter),
            TriggerEvent::AttacksWithAtLeast(n, filter) => {
                self.attacks_with_at_least_verb(n, filter)
            }
            TriggerEvent::AttacksAndIsntBlocked => {
                format!("{}{}", Self::unblocked_verb(trigger), this_combat(trigger))
            }
            TriggerEvent::Blocks { what: Some(what) } if trigger.batched => {
                self.blocks_one_or_more(*what)
            }
            TriggerEvent::Blocks { what: Some(what) } => self.blocks_what(what),
            TriggerEvent::Blocks { what: None } if trigger.batched => "block".to_owned(),
            TriggerEvent::Blocks { what: None } => "blocks".to_owned(),
            TriggerEvent::BecomesBlocked { by: Some(by) } if trigger.batched => {
                self.blocked_by_one_or_more(*by)
            }
            TriggerEvent::BecomesBlocked { by: None } if trigger.batched => {
                "become blocked".to_owned()
            }
            TriggerEvent::BecomesBlocked { by } => {
                let blocked = self.blocked_by("becomes blocked", by);
                if trigger.chosen_type {
                    format!("{blocked} of that color")
                } else {
                    blocked
                }
            }
            TriggerEvent::BecomesBlockedByAtLeast(n) => {
                format!("becomes blocked by {} or more creatures", number(n))
            }
            TriggerEvent::BlocksOrBecomesBlocked { by: Some(by) } if trigger.batched => {
                let creatures = (self.noun(*by, Kind::Permanent)).phrase_joined(
                    Kind::Permanent,
                    true,
                    "and/or",
                );
                format!(
                    "blocks or becomes blocked by one or more {creatures}{}",
                    this_combat(trigger)
                )
            }
            TriggerEvent::BlocksOrBecomesBlocked { by } => {
                let blocked = self.blocked_by("blocks or becomes blocked", by);
                format!("{blocked}{}", this_combat(trigger))
            }
            TriggerEvent::BlocksOrBecomesBlockedOnce => {
                "blocks or becomes blocked by one or more creatures".to_owned()
            }
            TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::BecomesTargetOfSpellOf(_)
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(_)
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::BecomesTargetOfAbilityOf(_)
            | TriggerEvent::AbilityTargetingOnly
            | TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility => self.becomes_target(trigger),
            TriggerEvent::BecomeTargetOfActivatedAbility => {
                "become the target of an activated ability".to_owned()
            }
            TriggerEvent::Mutates => "mutates".to_owned(),
            TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking => objects::becomes(trigger).to_owned(),
            event @ (TriggerEvent::BecomesAttached { .. } | TriggerEvent::EntersAttached(_)) => {
                self.becomes_attached(event)
            }
            TriggerEvent::BecomesUntapped => "becomes untapped".to_owned(),
            TriggerEvent::BecomesUnattached => "becomes unattached from a permanent".to_owned(),
            TriggerEvent::Sacrifices | TriggerEvent::SacrificedWhileCasting(_) => {
                "is sacrificed".to_owned()
            }
            TriggerEvent::Cycles => "is cycled".to_owned(),
            TriggerEvent::Acts(acts) => crate::render::acts::act_verb(acts),
            TriggerEvent::Exploits => "exploits a creature".to_owned(),
            TriggerEvent::ExploitsMatching(filter) => self.exploits_what(filter),
            TriggerEvent::Trains => "trains".to_owned(),
            TriggerEvent::Evolves => "evolves".to_owned(),
            TriggerEvent::Mentors => "mentors a creature".to_owned(),
            TriggerEvent::RevealFirstDraw
            | TriggerEvent::RevealFirstDrawOnYourTurn
            | TriggerEvent::RevealFirstDrawEachTurn
            | TriggerEvent::Miracle => "is revealed this way".to_owned(),
            TriggerEvent::PutIntoGraveyardByResolving => {
                "is put into a graveyard after resolving".to_owned()
            }
            TriggerEvent::Room(_) => "is entered".to_owned(),
            TriggerEvent::DealsDamage { .. } => self.deals_damage(trigger),
            TriggerEvent::IsDealtDamage { dealing, .. } => {
                format!("is dealt {}", damage::damage_phrase(dealing))
            }
            TriggerEvent::IsDealtDamageAtLeast(n) => format!("is dealt {n} or more damage"),
            TriggerEvent::TurnedFaceUp => "is turned face up".to_owned(),
            TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed => self.transforms_verb(trigger),
            TriggerEvent::BecomesMonstrous => "becomes monstrous".to_owned(),
            TriggerEvent::BecomesRenowned => "becomes renowned".to_owned(),
            TriggerEvent::Destroyed => "is destroyed".to_owned(),
            TriggerEvent::Fights if trigger.batched => "fight".to_owned(),
            TriggerEvent::Fights => "fights".to_owned(),
            TriggerEvent::BecomesPlotted => "becomes plotted".to_owned(),
            TriggerEvent::PhasesIn => "phases in".to_owned(),
            TriggerEvent::PhasesOut if trigger.batched => "phase out".to_owned(),
            TriggerEvent::PhasesOut => "phases out".to_owned(),
            TriggerEvent::AbilityTriggers { .. }
            | TriggerEvent::PlayerAttacks(_)
            | TriggerEvent::Taps
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::ControlChanges { .. }
            | TriggerEvent::DamagePreventedTo(_)
            | TriggerEvent::PlaysLand
            | TriggerEvent::PutOntoBattlefieldBy
            | TriggerEvent::Step(_)
            | TriggerEvent::FirstStep(_)
            | TriggerEvent::MainPhase
            | TriggerEvent::CreatesTokens
            | TriggerEvent::CreatesTokenEach
            | TriggerEvent::FinalSagaChapterResolves
            | TriggerEvent::Casts
            | TriggerEvent::CastsFrom(_)
            | TriggerEvent::CastUsingTeamwork
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::Copies
            | TriggerEvent::PlaysFrom { .. }
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::PlaysThisWay
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpell
            | TriggerEvent::PutOntoStack
            | TriggerEvent::ChoosesTargets
            | TriggerEvent::CommitsCrime
            | TriggerEvent::RingTempts
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::Mana(_)
            | TriggerEvent::Discards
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
            | TriggerEvent::ClassLevel(_)
            | TriggerEvent::Chapter { .. }
            | TriggerEvent::Reflexive
            | TriggerEvent::ReturnedByThis
            | TriggerEvent::Takes(_)
            | TriggerEvent::GainsLife
            | TriggerEvent::GainsLifeFromSpell(_)
            | TriggerEvent::LosesLife
            | TriggerEvent::LosesExactLife(_)
            | TriggerEvent::OpponentsLostLifeTogether
            | TriggerEvent::PlayerLoses
            | TriggerEvent::GetsCounters(_)
            | TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::CombatDamageToPlayersTogether(_)
            | TriggerEvent::OpponentsHitTogether
            | TriggerEvent::PutIntoGraveyard { .. }
            | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::ReturnedFromGraveyardToHand
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::PutIntoExile { .. }
            | TriggerEvent::PermanentOrCardPutIntoExile { .. }
            | TriggerEvent::ExiledFromLibrary { .. }
            | TriggerEvent::ExiledFromHandOrByYou
            | TriggerEvent::Exactly(_)
            | TriggerEvent::LastCounterRemoved(_)
            | TriggerEvent::CountersRemoved(_)
            | TriggerEvent::CountersPut(_)
            | TriggerEvent::CountersPutOnAny(_)
            | TriggerEvent::CounterThreshold { .. }
            | TriggerEvent::CountersPutAnywhere
            | TriggerEvent::DestroyedByOpponentSpellOrAbility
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
            | TriggerEvent::PermanentState { .. }
            | TriggerEvent::State(_) => String::new(),
        }
    }
}

/// " this combat", after the event of a trigger that lasts until the end of the combat phase.
fn this_combat(trigger: &Trigger) -> &'static str {
    if trigger.until == Some(Duration::EndOfCombat) {
        " this combat"
    } else {
        ""
    }
}

/// Whether `filter` names creatures without saying who controls or owns them.
pub(super) fn any_players_creature(filter: &crate::Filter) -> bool {
    let creature = crate::Filter::Types(crate::Types::CREATURE);
    match filter {
        crate::Filter::All(parts) => {
            parts.contains(&creature)
                && !parts
                    .iter()
                    .any(|part| matches!(part, crate::Filter::Whose(_) | crate::Filter::Owned(_)))
        }
        other => *other == creature,
    }
}
