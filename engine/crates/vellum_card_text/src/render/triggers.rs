//! The template of when a triggered ability triggers ([`Trigger`]): "when this creature
//! enters", "whenever you cast a noncreature spell", "at the beginning of your upkeep".

mod acting;
mod antecedent;
mod attackers;
mod damage;
mod mana;
mod objects;
mod parts;
mod steps_player;
mod targeted;
pub(super) use antecedent::{destroys_damaged_host, names_itself_again};
use parts::LATER_SPELL_ON_YOUR_TURN;
pub(super) use parts::drawn_card;
pub(super) use steps_player::names_the_steps_player;

use super::Ctx;
use super::designations::roman;
use super::filters::{Kind, need_not_be_creature};
use super::words::step_name;
use crate::continuous::Duration;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::ids::TurnStep;
use crate::trigger::{DamageTaker, Subject, Trigger, TriggerEvent};

impl Ctx {
    /// Render just the first instruction with the trigger's antecedent. Later instructions
    /// can follow a phrase that introduced a different object.
    pub(super) fn first_trigger_instruction(&mut self, effect: &Effect) -> Option<Vec<String>> {
        let (Some(trigger), Some(ability)) = (self.trigger, self.ability) else {
            return None;
        };
        let crate::Behavior::Data(Effect::Sequence([first, ..])) = ability.body() else {
            return None;
        };
        if !std::ptr::eq(first, effect) || !names_itself_again(trigger, &ability, effect) {
            return None;
        }
        Some(self.effect_on_it(effect))
    }

    /// An intervening condition becomes part of the trigger's introductory clause.
    pub(super) fn trigger_condition(
        &mut self,
        mut lead: String,
        ability: &crate::Ability,
    ) -> String {
        if let (Some(trigger), Some(&condition)) = (ability.trigger(), ability.condition()) {
            // "Whenever a land you control enters, if Cosima is exiled": an ability it has only there.
            if ability.zones() == crate::ZoneSet::EXILE
                && condition
                    == crate::Condition::Is(crate::effect::Objects::This, crate::Filter::Any)
            {
                return format!("{lead}, if {} is exiled", self.this);
            }
            // "Whenever this creature attacks while saddled": a status of the object the
            // trigger names is said by its adjective alone.
            if ability.condition_at_trigger_only()
                && matches!(trigger.subject, Subject::This)
                && let crate::Condition::Is(crate::effect::Objects::This, filter) = condition
                && let Some(status) = self
                    .noun(filter, super::filters::Kind::Permanent)
                    .adjectives_only()
            {
                lead.push_str(" while ");
                lead.push_str(&status);
                return lead;
            }
            // "Whenever you cast a spell during your turn other than your first spell that
            // turn".
            if ability.condition_at_trigger_only()
                && trigger.event == TriggerEvent::Casts
                && trigger.whose == Players::You
                && condition == LATER_SPELL_ON_YOUR_TURN
            {
                return lead + " during your turn other than your first spell that turn";
            }
            if let Some(when) = self.during_event(ability, condition) {
                return lead + &when;
            }
            self.this_is_it = matches!(trigger.subject, Subject::This);
            let condition = self.intervening_condition(trigger, condition);
            self.this_is_it = false;
            // A fact of the event that cannot change is said as an "if" all the same.
            let first_cast = matches!(
                ability.condition(),
                Some(crate::Condition::FirstCastThisTurn { .. })
            );
            lead.push_str(if ability.condition_at_trigger_only() && !first_cast {
                " while "
            } else {
                ", if "
            });
            lead.push_str(&condition);
        }
        lead
    }

    #[allow(clippy::too_many_lines)] // One arm per trigger event, each a line or few.
    fn event_text(&mut self, trigger: &Trigger) -> String {
        let (who, third) = self.trigger_player(trigger.whose);
        let player_verb = |base: &str| {
            if third {
                format!("{who} {base}s")
            } else {
                format!("{who} {base}")
            }
        };
        if let (true, Subject::A(filter)) = (trigger.or_you, trigger.subject) {
            let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
            let verb = self.becomes_target(trigger);
            return format!("whenever you and/or at least one {noun} {verb}");
        }
        match trigger.event {
            // Who turned it, rather than whose it is: "whenever you turn a permanent face up".
            TriggerEvent::TurnedFaceUp if trigger.whose != Players::EachPlayer => {
                let Subject::A(filter) = trigger.subject else {
                    return String::new();
                };
                let noun = self
                    .noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("whenever {} {noun} face up", player_verb("turn"))
            }
            TriggerEvent::AbilityTriggers {
                cause: crate::Cause::Attacking,
            } => {
                let Subject::A(filter) = trigger.subject else {
                    return String::new();
                };
                let noun = self
                    .noun(filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!(
                    "whenever {noun} attacking causes a triggered ability of that creature to trigger"
                )
            }
            TriggerEvent::AbilityTriggers {
                cause: crate::Cause::Entering,
            } => "whenever a permanent entering causes a triggered ability to trigger".to_owned(),
            TriggerEvent::ClassLevel(level) => format!("when this Class becomes level {level}"),
            TriggerEvent::Miracle => "when you reveal this card this way".to_owned(),
            TriggerEvent::Room(_) => "when you move your venture marker into this room".to_owned(),
            TriggerEvent::Chapter { first, last } => {
                (first..=last).map(roman).collect::<Vec<_>>().join(", ")
            }
            TriggerEvent::Enters
            | TriggerEvent::EntersFrom(_)
            | TriggerEvent::EntersFromOrCastFrom(_)
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::DiesOrExiled
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::Leaves
            | TriggerEvent::LeavesWithoutDying
            | TriggerEvent::ReturnedToHand
            | TriggerEvent::ExiledToCraft
            | TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::Blocks { .. }
            | TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::BecomesTargetOfSpellOf(_)
            | TriggerEvent::PhasesIn
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::BecomesTargetOfAbilityOf(_)
            | TriggerEvent::EntersTransformed
            | TriggerEvent::Mutates
            | TriggerEvent::Exploits
            | TriggerEvent::ExploitsMatching(_)
            | TriggerEvent::Trains
            | TriggerEvent::DealsDamage { .. }
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::BecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::AttacksWith(_)
            | TriggerEvent::AttacksWithOther(_)
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::BecomesAttached { .. }
            | TriggerEvent::IsDealtDamageAtLeast(_)
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::Permanent,
                ..
            } => self.object_trigger_text(trigger),
            TriggerEvent::UntapsInUntapStep => {
                let what = (self.batched_subject(trigger, Kind::Permanent))
                    .unwrap_or_else(|| "one or more permanents".to_owned());
                let step = self.whose_step(trigger, "untap step");
                format!("whenever {} {what} during {step}", player_verb("untap"))
            }
            // "Whenever you sacrifice another creature", "whenever a player sacrifices a
            // permanent".
            TriggerEvent::Sacrifices => {
                // "Whenever you sacrifice one or more Foods".
                let what = if let Some(several) = self.batched_subject(trigger, Kind::Permanent) {
                    several
                } else {
                    match trigger.subject {
                        Subject::Another(filter) => format!(
                            "another {}",
                            self.noun(filter, Kind::Permanent).singular(Kind::Permanent)
                        ),
                        Subject::A(filter) => self
                            .noun(filter, Kind::Permanent)
                            .indefinite(Kind::Permanent),
                        // "Whenever you sacrifice this artifact or another artifact".
                        Subject::ThisOr(filter) => {
                            let other = self.noun(filter, Kind::Permanent);
                            format!(
                                "{} or another {}",
                                self.this,
                                other.singular(Kind::Permanent)
                            )
                        }
                        Subject::This
                        | Subject::AttachedTo
                        | Subject::Carried(_)
                        | Subject::AttackingYouOrYourPlaneswalkers => self.this.clone(),
                    }
                };
                format!("whenever {} {what}", player_verb("sacrifice"))
            }
            // CR 702.29c: "When you cycle this card"; "whenever you cycle another card".
            TriggerEvent::Cycles => match trigger.subject {
                Subject::This => format!("when {} this card", player_verb("cycle")),
                Subject::Another(filter) => {
                    let kind = Kind::Card(None);
                    let card = self.noun(filter, kind).singular(kind);
                    format!("whenever {} another {card}", player_verb("cycle"))
                }
                Subject::A(filter) => {
                    let card = self
                        .noun(filter, Kind::Card(None))
                        .indefinite(Kind::Card(None));
                    format!("whenever {} {card}", player_verb("cycle"))
                }
                Subject::AttachedTo
                | Subject::Carried(_)
                | Subject::AttackingYouOrYourPlaneswalkers
                | Subject::ThisOr(_) => format!("whenever {} a card", player_verb("cycle")),
            },
            TriggerEvent::IsDealtDamage { to, combat } => {
                self.dealt_damage_text(trigger, to, combat)
            }
            TriggerEvent::CountersPut(kind) | TriggerEvent::CountersPutOnAny(kind) => {
                self.counters_put_text(trigger, kind)
            }
            TriggerEvent::CounterThreshold { kind, threshold } => {
                self.counter_threshold_text(trigger, kind, threshold)
            }
            TriggerEvent::CountersPutAnywhere => format!(
                "whenever {} one or more counters on a permanent or player",
                player_verb("put")
            ),
            TriggerEvent::ControlChanges { from } => self.control_changes_text(trigger, from),
            TriggerEvent::LastCounterRemoved(kind) | TriggerEvent::CountersRemoved(kind) => {
                self.counters_removed_text(trigger, kind)
            }
            TriggerEvent::PlayerAttacks(declared) => self.player_attacks_text(trigger, declared),
            // Only a turn's first main phase is precombat, so the first postcombat one is its
            // second.
            TriggerEvent::FirstStep(TurnStep::PostcombatMain) => {
                let step = self.whose_step(trigger, "second main phase");
                format!("at the beginning of {step}")
            }
            TriggerEvent::FirstStep(step) => {
                let step = self.whose_step(trigger, &format!("first {}", step_name(step)));
                format!("at the beginning of {step} each turn")
            }
            TriggerEvent::Step(step) => self.step_text(trigger, step),
            TriggerEvent::MainPhase
                if trigger.whose == Players::You
                    && !trigger.delayed
                    && !trigger.next_turn
                    && !trigger.exact_turn =>
            {
                "at the beginning of each of your main phases".to_owned()
            }
            TriggerEvent::MainPhase => format!(
                "at the beginning of {}",
                self.whose_step(trigger, "main phase")
            ),
            TriggerEvent::CreatesTokens => {
                let tokens = match trigger.subject {
                    Subject::A(crate::Filter::Any)
                    | Subject::This
                    | Subject::AttachedTo
                    | Subject::Carried(_)
                    | Subject::AttackingYouOrYourPlaneswalkers
                    | Subject::ThisOr(_) => "tokens".to_owned(),
                    Subject::Another(crate::Filter::Any) => "other tokens".to_owned(),
                    Subject::A(filter) | Subject::Another(filter) => {
                        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                        let other = if matches!(trigger.subject, Subject::Another(_)) {
                            "other "
                        } else {
                            ""
                        };
                        format!("{other}{noun} tokens")
                    }
                };
                format!("whenever {} one or more {tokens}", player_verb("create"))
            }
            TriggerEvent::CreatesTokenEach => {
                let token = match trigger.subject {
                    Subject::A(crate::Filter::Any)
                    | Subject::This
                    | Subject::AttachedTo
                    | Subject::Carried(_)
                    | Subject::AttackingYouOrYourPlaneswalkers
                    | Subject::ThisOr(_) => "a token".to_owned(),
                    Subject::Another(crate::Filter::Any) => "another token".to_owned(),
                    Subject::A(filter) | Subject::Another(filter) => {
                        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
                        if matches!(trigger.subject, Subject::Another(_)) {
                            format!("another {noun} token")
                        } else {
                            format!("{} token", super::words::with_article(&noun))
                        }
                    }
                };
                format!("whenever {} {token}", player_verb("create"))
            }
            TriggerEvent::FinalSagaChapterResolves => {
                let owner = match trigger.whose {
                    Players::You => " you control",
                    Players::EachOpponent => " an opponent controls",
                    Players::EachPlayer => "",
                    _ => " that player controls",
                };
                format!("whenever the final chapter ability of a Saga{owner} resolves")
            }
            TriggerEvent::PlaysLand => self.plays_land_text(trigger, &player_verb("play")),
            TriggerEvent::PlaysExiledWithThis => {
                format!(
                    "when {} a card exiled with {}",
                    player_verb("play"),
                    self.this
                )
            }
            TriggerEvent::Casts => self.cast_trigger_text(trigger, &player_verb("cast"), None),
            TriggerEvent::CastsFrom(zone) => {
                self.cast_trigger_text(trigger, &player_verb("cast"), Some(zone))
            }
            TriggerEvent::PlaysFrom { from, lands } => self.plays_from_text(
                trigger,
                from,
                lands,
                &player_verb("play"),
                &player_verb("cast"),
            ),
            TriggerEvent::CastsOrCopies => self.cast_or_copy_text(trigger, &who, third),
            TriggerEvent::ReturnedByThis => self.returned_by_this_text(trigger),
            TriggerEvent::YouBecomeTargetOfSpellOrAbility => self.you_become_target(trigger),
            TriggerEvent::CommitsCrime => format!("whenever {} a crime", player_verb("commit")),
            TriggerEvent::Acts(acts) => self.acts_trigger_text(trigger, acts, &who, third),
            TriggerEvent::Expends(n) => super::acts::expends_trigger_text(n, &who, third),
            TriggerEvent::TappedForMana => self.tapped_for_mana_text(trigger, &player_verb("tap")),
            TriggerEvent::ManaAbilityResolves => self.mana_ability_resolves_text(trigger),
            TriggerEvent::Taps => self.taps_trigger_text(trigger, &player_verb("tap")),
            TriggerEvent::RingTempts => format!("whenever the Ring tempts {who}"),
            TriggerEvent::ChoosesRingBearer => super::ring::chosen(&player_verb("choose"), third),
            TriggerEvent::UnlocksDoor => format!("when {} this door", player_verb("unlock")),
            TriggerEvent::FullyUnlocksRoom => {
                format!("whenever {} a Room", player_verb("fully unlock"))
            }
            // "Whenever one or more players discard one or more cards": one event for all of
            // them (CR 603.2c).
            TriggerEvent::Discards
                if trigger.batched
                    && trigger.whose == Players::EachPlayer
                    && matches!(trigger.subject, Subject::A(crate::filter::Filter::Any)) =>
            {
                "whenever one or more players discard one or more cards".to_owned()
            }
            TriggerEvent::Discards => self.discards_text(trigger, &player_verb("discard")),
            TriggerEvent::PutIntoGraveyard { .. }
            | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::LeavesGraveyard => self.graveyard_trigger_text(trigger),
            TriggerEvent::PutIntoExile { from } => self.exile_trigger_text(trigger, from),
            TriggerEvent::PermanentOrCardPutIntoExile { from } => {
                self.exile_of_either_text(trigger, from)
            }
            TriggerEvent::Draws(draws) => {
                let card = drawn_card(draws, trigger.whose);
                format!("whenever {} {card}", player_verb("draw"))
            }
            TriggerEvent::WinsCoinFlip => format!("whenever {} a coin flip", player_verb("win")),
            TriggerEvent::RolledDice => super::dice::rolled(&player_verb("roll"), None),
            TriggerEvent::RolledNatural(n) => super::dice::rolled(&player_verb("roll"), Some(n)),
            TriggerEvent::GainsLife => format!("whenever {} life", player_verb("gain")),
            TriggerEvent::LosesLife => format!("whenever {} life", player_verb("lose")),
            TriggerEvent::LosesExactLife(n) => self.loses_exact_life_text(trigger, n),
            TriggerEvent::PlayerLoses => format!("when {} the game", player_verb("lose")),
            TriggerEvent::GetsCounters(kind) => {
                let counters = if kind == crate::CounterKind::Energy {
                    "{E}".to_owned()
                } else {
                    format!("{} counters", kind.name())
                };
                format!("whenever {} one or more {counters}", player_verb("get"))
            }
            // "When Dark Depths has no ice counters on it": the object is the subject.
            TriggerEvent::State(&Condition::Compare(
                Amount::Counters(Objects::This, kind),
                Comparison::Equal | Comparison::AtMost,
                Amount::Fixed(0),
            )) => format!("when {} has no {} counters on it", self.this, kind.name()),
            TriggerEvent::State(&condition) => format!("when {}", self.condition(condition)),
            // Its condition is the instruction's that makes it trigger (`Ctx::reflexive`).
            TriggerEvent::Reflexive => (self.triggering_mana()).map_or_else(
                || "when you do".to_owned(),
                |rider| self.mana_spent_on(rider),
            ),
            TriggerEvent::Takes(designation) => {
                let ((base, _), words) = super::conditions::taking(designation);
                format!("whenever {} {words}", player_verb(base))
            }
            TriggerEvent::CombatDamageBatch | TriggerEvent::CombatDamageBatchOrBattle => {
                let creatures = match trigger.subject {
                    Subject::A(filter) | Subject::Another(filter) => {
                        self.noun(filter, Kind::Permanent).plural(Kind::Permanent)
                    }
                    Subject::This
                    | Subject::AttachedTo
                    | Subject::Carried(_)
                    | Subject::AttackingYouOrYourPlaneswalkers
                    | Subject::ThisOr(_) => "creatures".to_owned(),
                };
                if self.is_taken_by_attacker() {
                    return "whenever you're dealt combat damage".to_owned();
                }
                let this_turn = trigger.until == Some(Duration::EndOfTurn);
                let recipient = match (this_turn, trigger.whose) {
                    (true, Players::EachPlayer) => "one or more players",
                    _ => &who,
                };
                let recipient = if trigger.event == TriggerEvent::CombatDamageBatchOrBattle {
                    format!("{recipient} or battle")
                } else {
                    recipient.to_owned()
                };
                let duration = if this_turn { " this turn" } else { "" };
                // "One or more creatures you control each with power greater than its base power
                // deals combat damage": what each is compared with is its own.
                if let Subject::A(filter) | Subject::Another(filter) = trigger.subject
                    && filter.reads_base_power()
                {
                    let creatures = creatures.replacen(" with power", " each with power", 1);
                    return format!(
                        "whenever one or more {creatures} deals combat damage to \
                         {recipient}{duration}"
                    );
                }
                format!(
                    "whenever one or more {creatures} deal combat damage to {recipient}{duration}"
                )
            }
        }
    }

    /// The noun the trigger's event gives what it is about, before [`Ctx::triggered_on`]
    /// decides whether "it" will do.
    #[allow(clippy::too_many_lines)] // One exhaustive match, a line per event.
    pub(super) fn triggered_noun(&self) -> String {
        let Some(trigger) = self.trigger else {
            // "That land", what a replacement keeps from being destroyed.
            let said = self.attached_said.as_ref();
            return said.map_or_else(|| "it".to_owned(), |noun| format!("that {noun}"));
        };
        if super::acts::casts_or_activates(trigger) {
            return "that spell or ability".to_owned();
        }
        match trigger.event {
            // "When this creature becomes the target of a spell or ability, sacrifice it."
            // So too "Whenever this creature attacks and isn't blocked, it gets +2/+0 until end
            // of combat."
            TriggerEvent::BecomesTarget | TriggerEvent::AttacksAndIsntBlocked
                if matches!(trigger.subject, Subject::This) =>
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
            | TriggerEvent::BecomesTargetOfBackupAbility => "that ability",
            TriggerEvent::Enters if self.names_equipment(trigger.subject) => "that Equipment",
            TriggerEvent::Casts if trigger.this_turn => "it",
            TriggerEvent::Discards
            | TriggerEvent::Draws(_)
            | TriggerEvent::RolledDice
            | TriggerEvent::WinsCoinFlip
            | TriggerEvent::RolledNatural(_)
            | TriggerEvent::PutIntoGraveyard { .. } | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::PutIntoExile { .. }
            | TriggerEvent::PermanentOrCardPutIntoExile { .. }
            | TriggerEvent::Cycles
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::PlaysFrom { lands: true, .. }
            | TriggerEvent::DiesOrExiled
            // "When you do, exile that card": the card a permanent entered as a copy of.
            | TriggerEvent::Reflexive => "that card",
            TriggerEvent::Casts
            | TriggerEvent::CastsFrom(_)
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::PlaysFrom { lands: false, .. }
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellOf(_) => "that spell",
            TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility => "that spell or ability",
            TriggerEvent::CreatesTokens => "those tokens",
            TriggerEvent::CreatesTokenEach => "that token",
            TriggerEvent::Exploits | TriggerEvent::ExploitsMatching(_) => "the exploited creature",
            TriggerEvent::PlaysLand => "that land",
            TriggerEvent::BecomesAttached { to, .. }
                if super::enchanted_type(*to) == Some(crate::Types::CREATURE) =>
            {
                "that creature"
            }
            TriggerEvent::Leaves
            | TriggerEvent::BecomesAttached { .. }
            | TriggerEvent::ControlChanges { .. }
            | TriggerEvent::LeavesWithoutDying
            | TriggerEvent::ReturnedToHand
            | TriggerEvent::ExiledToCraft
            | TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::Taps
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::Sacrifices
            | TriggerEvent::ClassLevel(_)
            | TriggerEvent::Chapter { .. }
            | TriggerEvent::FinalSagaChapterResolves => "that permanent",
            TriggerEvent::Trains
            | TriggerEvent::BecomesTargetOfAbilityOf(_)
            | TriggerEvent::Enters
            | TriggerEvent::EntersFrom(_)
            | TriggerEvent::EntersFromOrCastFrom(_)
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::DiesTotalingPower
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::Attacks
            | TriggerEvent::AttacksBattle
            | TriggerEvent::AttacksWith(_)
            | TriggerEvent::AttacksWithOther(_)
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::Blocks { .. }
            | TriggerEvent::Mutates
            | TriggerEvent::PlayerAttacks(_)
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::EntersTransformed
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::BecomesBlocked { by: Some(_) }
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::IsDealtDamageAtLeast(_)
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::Permanent,
                ..
            } => "that creature",
            TriggerEvent::Step(_)
            | TriggerEvent::FirstStep(_)
            | TriggerEvent::MainPhase
            | TriggerEvent::Takes(_)
            | TriggerEvent::GainsLife
            | TriggerEvent::LosesLife
            | TriggerEvent::LosesExactLife(_)
            | TriggerEvent::PlayerLoses
            | TriggerEvent::GetsCounters(_)
            | TriggerEvent::Miracle
            | TriggerEvent::Room(_)
            | TriggerEvent::ReturnedByThis
            | TriggerEvent::LastCounterRemoved(_)
            | TriggerEvent::CountersRemoved(_)
            | TriggerEvent::State(_)
            | TriggerEvent::CommitsCrime
            | TriggerEvent::RingTempts
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::Expends(_)
            | TriggerEvent::TappedForMana
            | TriggerEvent::ManaAbilityResolves
            // "Whenever one or more counters are put on this creature, tap it."
            | TriggerEvent::CountersPut(_)
            | TriggerEvent::CountersPutOnAny(_)
            | TriggerEvent::CounterThreshold { .. }
            | TriggerEvent::CountersPutAnywhere
            // "Whenever a creature deals damage to you, destroy it": the source.
            | TriggerEvent::IsDealtDamage {
                to: DamageTaker::Player | DamageTaker::PlayerBySource,
                ..
            }
            // "Whenever this creature becomes blocked, it gets +1/+1": the attacker itself.
            | TriggerEvent::BecomesBlocked { by: None }
            // "Whenever this or another Spirit becomes the target of a spell, it phases out."
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::PhasesIn => "it",
            TriggerEvent::CombatDamageBatch | TriggerEvent::CombatDamageBatchOrBattle => {
                "those creatures"
            }
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PermanentBySource | DamageTaker::PlayerOrPermanentBySource,
                ..
            } => "that source",
            TriggerEvent::Acts(acts) => super::acts::act_object(acts, trigger.subject),
            TriggerEvent::DealsDamage { to, .. } => damage::damaged(to),
        }
        .to_owned()
    }

    /// What happens to the object: "enters", "dies", "leaves the battlefield", "attacks", "deals combat damage to a
    /// player".
    #[allow(clippy::too_many_lines)]
    pub(super) fn event_verb(&mut self, trigger: &Trigger) -> String {
        match trigger.event {
            TriggerEvent::Enters if trigger.batched => "enter".to_owned(),
            TriggerEvent::Enters => "enters".to_owned(),
            TriggerEvent::EntersFrom(zone) => {
                let place = super::filters::zone_name(zone);
                if zone == crate::Zone::Exile {
                    format!("enters from {place}")
                } else if trigger.whose != Players::EachPlayer {
                    format!("enters from {} {place}", self.possessive(trigger.whose))
                } else {
                    format!("enters from a {place}")
                }
            }
            TriggerEvent::EntersFromOrCastFrom(zone) => {
                let place = super::filters::zone_name(zone);
                let from = if zone == crate::Zone::Exile {
                    place.to_owned()
                } else {
                    format!("a {place}")
                };
                let (enters, which) = if trigger.batched {
                    ("enter", "one or more of them")
                } else {
                    ("enters", "it")
                };
                format!("{enters}, if {which} entered from {from} or was cast from {from}")
            }
            TriggerEvent::EntersUntapped => "enters untapped".to_owned(),
            TriggerEvent::EntersAttacking => "enters attacking".to_owned(),
            TriggerEvent::Dies
                if matches!(trigger.subject, Subject::This)
                    && (self.granted_to_any_permanent
                        || (self.face)
                            .is_some_and(|face| !face.types.contains(crate::Types::CREATURE))
                            && self.this != super::THIS_CREATURE
                            && self.this != "this token") =>
            {
                "is put into a graveyard from the battlefield".to_owned()
            }
            // "Whenever another creature or artifact you control is put into a graveyard from
            // the battlefield": "dies" is said of creatures and planeswalkers only (see CR
            // 700.4).
            TriggerEvent::Dies
                if !trigger.batched
                    && matches!(
                        trigger.subject,
                        Subject::A(filter) | Subject::Another(filter)
                            if need_not_be_creature(&filter)
                                && !creature_or_planeswalker(&filter)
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
            TriggerEvent::Dies => "dies".to_owned(),
            TriggerEvent::DiesOrExiled if trigger.batched => "die or are put into exile".to_owned(),
            // An artifact is "put into a graveyard": only creatures and planeswalkers die.
            TriggerEvent::DiesOrExiled
                if matches!(
                    trigger.subject,
                    Subject::A(filter) | Subject::Another(filter)
                        if need_not_be_creature(&filter) && !creature_or_planeswalker(&filter)
                ) =>
            {
                "is put into a graveyard from the battlefield or is put into exile from the \
                 battlefield"
                    .to_owned()
            }
            TriggerEvent::DiesOrExiled => "dies or is put into exile".to_owned(),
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
            TriggerEvent::Attacks if trigger.whose == Players::EachOpponent => {
                "attacks an opponent".to_owned()
            }
            TriggerEvent::Attacks if trigger.whose != Players::EachPlayer => {
                format!("attacks {}", self.player(trigger.whose))
            }
            TriggerEvent::Attacks => "attacks".to_owned(),
            TriggerEvent::AttacksBattle => "attacks a battle".to_owned(),
            TriggerEvent::AttacksWith(declared) => Self::attacks_with_verb(declared),
            TriggerEvent::AttacksWithOther(filter) => self.attacks_with_other_verb(filter),
            TriggerEvent::AttacksAndIsntBlocked => "attacks and isn't blocked".to_owned(),
            TriggerEvent::Blocks { what: Some(what) } => self.blocks_what(what),
            TriggerEvent::Blocks { what: None } => "blocks".to_owned(),
            TriggerEvent::BecomesBlocked { by } => self.blocked_by("becomes blocked", by),
            TriggerEvent::BlocksOrBecomesBlocked { by } => {
                self.blocked_by("blocks or becomes blocked", by)
            }
            TriggerEvent::BecomesTarget
            | TriggerEvent::BecomesTargetOfSpell
            | TriggerEvent::BecomesTargetOfSpellPermanent
            | TriggerEvent::BecomesTargetOfSpellOf(_)
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::BecomesTargetOfAbilityOf(_) => self.becomes_target(trigger),
            TriggerEvent::Mutates => "mutates".to_owned(),
            TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking => objects::becomes(trigger).to_owned(),
            TriggerEvent::BecomesAttached {
                to,
                no_greater_mana_value,
            } => self.becomes_attached(*to, no_greater_mana_value),
            TriggerEvent::BecomesUntapped => "becomes untapped".to_owned(),
            TriggerEvent::Sacrifices => "is sacrificed".to_owned(),
            TriggerEvent::Cycles => "is cycled".to_owned(),
            TriggerEvent::Acts(acts) => super::acts::act_verb(acts),
            TriggerEvent::Exploits => "exploits a creature".to_owned(),
            TriggerEvent::ExploitsMatching(filter) => self.exploits_what(filter),
            TriggerEvent::Trains => "trains".to_owned(),
            TriggerEvent::Miracle => "is revealed this way".to_owned(),
            TriggerEvent::Room(_) => "is entered".to_owned(),
            TriggerEvent::DealsDamage { .. } => self.deals_damage(trigger),
            TriggerEvent::IsDealtDamage { combat: false, .. } => "is dealt damage".to_owned(),
            TriggerEvent::IsDealtDamage { combat: true, .. } => "is dealt combat damage".to_owned(),
            TriggerEvent::IsDealtDamageAtLeast(n) => format!("is dealt {n} or more damage"),
            TriggerEvent::TurnedFaceUp => "is turned face up".to_owned(),
            TriggerEvent::Transforms if matches!(trigger.subject, Subject::A(_)) => {
                Self::transforms_verb(trigger)
            }
            TriggerEvent::Transforms | TriggerEvent::EntersOrTransformsInto => {
                self.transforms_into(trigger.event)
            }
            TriggerEvent::EntersTransformed => "enters transformed".to_owned(),
            TriggerEvent::BecomesMonstrous => "becomes monstrous".to_owned(),
            TriggerEvent::BecomesPlotted => "becomes plotted".to_owned(),
            TriggerEvent::PhasesIn => "phases in".to_owned(),
            TriggerEvent::AbilityTriggers { .. }
            | TriggerEvent::PlayerAttacks(_)
            | TriggerEvent::Taps
            | TriggerEvent::UntapsInUntapStep
            | TriggerEvent::ControlChanges { .. }
            | TriggerEvent::PlaysLand
            | TriggerEvent::Step(_)
            | TriggerEvent::FirstStep(_)
            | TriggerEvent::MainPhase
            | TriggerEvent::CreatesTokens
            | TriggerEvent::CreatesTokenEach
            | TriggerEvent::FinalSagaChapterResolves
            | TriggerEvent::Casts
            | TriggerEvent::CastsFrom(_)
            | TriggerEvent::CastsOrCopies
            | TriggerEvent::PlaysFrom { .. }
            | TriggerEvent::PlaysExiledWithThis
            | TriggerEvent::YouBecomeTargetOfSpellOrAbility
            | TriggerEvent::CommitsCrime
            | TriggerEvent::RingTempts
            | TriggerEvent::ChoosesRingBearer
            | TriggerEvent::UnlocksDoor
            | TriggerEvent::FullyUnlocksRoom
            | TriggerEvent::Expends(_)
            | TriggerEvent::TappedForMana
            | TriggerEvent::ManaAbilityResolves
            | TriggerEvent::Discards
            | TriggerEvent::Draws(_)
            | TriggerEvent::RolledDice
            | TriggerEvent::WinsCoinFlip
            | TriggerEvent::RolledNatural(_)
            | TriggerEvent::ClassLevel(_)
            | TriggerEvent::Chapter { .. }
            | TriggerEvent::Reflexive
            | TriggerEvent::ReturnedByThis
            | TriggerEvent::Takes(_)
            | TriggerEvent::GainsLife
            | TriggerEvent::LosesLife
            | TriggerEvent::LosesExactLife(_)
            | TriggerEvent::PlayerLoses
            | TriggerEvent::GetsCounters(_)
            | TriggerEvent::CombatDamageBatch
            | TriggerEvent::CombatDamageBatchOrBattle
            | TriggerEvent::PutIntoGraveyard { .. }
            | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::LeavesGraveyard
            | TriggerEvent::PutIntoExile { .. }
            | TriggerEvent::PermanentOrCardPutIntoExile { .. }
            | TriggerEvent::LastCounterRemoved(_)
            | TriggerEvent::CountersRemoved(_)
            | TriggerEvent::CountersPut(_)
            | TriggerEvent::CountersPutOnAny(_)
            | TriggerEvent::CounterThreshold { .. }
            | TriggerEvent::CountersPutAnywhere
            | TriggerEvent::State(_) => String::new(),
        }
    }
}

/// Whether `filter` accepts only creatures and planeswalkers.
fn creature_or_planeswalker(filter: &crate::Filter) -> bool {
    let both = crate::Types::CREATURE.union(crate::Types::PLANESWALKER);
    match filter {
        crate::Filter::Types(types) => both.contains(*types),
        crate::Filter::All(parts) => parts.iter().any(creature_or_planeswalker),
        crate::Filter::AnyOf(parts) => parts.iter().all(creature_or_planeswalker),
        _ => false,
    }
}
