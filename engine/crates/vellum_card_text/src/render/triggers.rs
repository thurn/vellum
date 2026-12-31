//! The template of when a triggered ability triggers ([`Trigger`]): "when this creature
//! enters", "whenever you cast a noncreature spell", "at the beginning of your upkeep".

mod acting;
mod antecedent;
mod attackers;
mod cancelable;
mod control_lost;
mod damage;
mod drawn;
mod mana;
mod named;
mod objects;
mod parts;
mod reveals;
mod steps_player;
mod targeted;
mod verbs;
pub(super) use antecedent::{destroys_damaged_host, names_itself_again};
pub(super) use attackers::attacks_with_anothers;
pub(super) use drawn::drawn_card;
pub(super) use steps_player::names_the_steps_player;

use super::Ctx;
use super::designations::roman;
use super::filters::Kind;
use super::words::step_name;
use crate::continuous::Duration;
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::render::whole_sentences::as_you_cast_it;
use crate::trigger::{DamageTaker, Dealing, DealtTo, Declared, Subject, Trigger, TriggerEvent};

impl Ctx {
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
            // "This ability triggers only if ...", said once the ability has said what it does
            // ([`Ctx::triggered`]).
            if ability.condition_at_trigger_only() && condition == Condition::EMINENT {
                return lead;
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
            if ability.condition_at_trigger_only()
                && trigger.event == TriggerEvent::Casts
                && trigger.whose == Players::You
                && let Some(text) = parts::cast_on_your_turn(&lead, condition)
            {
                return text;
            }
            // "Whenever you cast a spell with one or more targets".
            if trigger.event == TriggerEvent::Casts
                && condition
                    == Condition::Compare(
                        Amount::TriggeringTargets,
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    )
            {
                return format!("{lead} with one or more targets");
            }
            // "Whenever a creature becomes tapped during your turn, if it's the first time ...".
            if ability.condition_at_trigger_only()
                && let Condition::All(&[Condition::TurnOf(Players::You), rest]) = condition
                && rest.settled_by_event()
            {
                let rest = self.intervening_condition(trigger, rest);
                if self.names_the_first_spell(ability, trigger) {
                    return format!("when you cast that spell, if {rest}");
                }
                let lead = parts::cast_on_your_turn(&lead, Condition::TurnOf(Players::You))
                    .unwrap_or_else(|| format!("{lead} during your turn"));
                return format!("{lead}, if {rest}");
            }
            if ability.condition_at_trigger_only()
                && let Some(said) = self.all_of_yours_attack(trigger, condition)
            {
                return said;
            }
            if let Some(said) = self.during_event(ability, condition, &lead) {
                return said;
            }
            self.this_is_it = matches!(trigger.subject, Subject::This);
            let condition = self.intervening_condition(trigger, as_you_cast_it(condition));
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

    /// Whether `ability` triggers as you cast the first spell of your turn, which the ability before it
    /// in its paragraph is about: "The first spell you cast during each of your turns has assist. When
    /// you cast that spell, ...".
    fn names_the_first_spell(&self, ability: &crate::Ability, trigger: &Trigger) -> bool {
        let first_of_all = trigger.event == TriggerEvent::Casts
            && trigger.whose == Players::You
            && matches!(trigger.subject, Subject::A(Filter::Any))
            && trigger.cast_number == Some(crate::trigger::CastNumber::ByCaster(1));
        if !(ability.shares_paragraph() && first_of_all) {
            return false;
        }
        let before = self.face.and_then(|face| {
            let at = (face.abilities.iter()).position(|one| std::ptr::eq(one, ability))?;
            face.abilities.get(at.checked_sub(1)?)
        });
        before.is_some_and(|before| {
            before.condition() == Some(&Condition::TurnOf(Players::You))
                && before.rule().is_some_and(|rule| {
                    rule.players == Players::You && rule.what.first_cast_of() == Some(Filter::Any)
                })
        })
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
        // Damage dealt to one player at one time is counted for each source, whatever it is, so
        // the text names the player dealt it: a spell deals damage too (CR 120.1).
        if let TriggerEvent::DealsDamage {
            dealing: Dealing::Any,
            to: DealtTo::Player,
            at_least: Some(n @ 2..),
            exactly_toughness: false,
        } = trigger.event
            && matches!(trigger.subject, Subject::A(Filter::Any))
            && !trigger.chosen_name
            && trigger.until.is_none()
        {
            let is = if third { "is" } else { "are" };
            return format!("whenever {who} {is} dealt {n} or more damage by a single source");
        }
        match trigger.event {
            TriggerEvent::ReturnedToHand
                if let Some(text) = self.returned_to_your_hand(trigger) =>
            {
                text
            }
            TriggerEvent::AttacksWith(Declared::ALONE)
                if let Some(text) = self.attacks_a_player_alone(trigger) =>
            {
                text
            }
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
            } => self.attacking_causes_trigger(trigger),
            TriggerEvent::AbilityTriggers {
                cause: crate::Cause::Entering,
            } => "whenever a permanent entering causes a triggered ability to trigger".to_owned(),
            TriggerEvent::AbilityTriggers {
                cause: crate::Cause::OwnEntry,
            } => self.own_entry_causes_trigger(trigger),
            TriggerEvent::AbilityTriggers {
                cause: crate::Cause::FinalChapter,
            } => "whenever the final chapter ability of a Saga you control triggers".to_owned(),
            TriggerEvent::DestroyedByOpponentSpellOrAbility => self.destroyed_by_opponent(trigger),
            TriggerEvent::PutIntoGraveyardByOpponent => self.graveyard_by_opponent(trigger),
            TriggerEvent::DrawsChosenName => {
                "when the chosen player draws a card with the chosen name".to_owned()
            }
            TriggerEvent::PermanentState { filter, condition } => {
                self.permanent_state(*filter, *condition)
            }
            TriggerEvent::ClassLevel(level) => format!("when this Class becomes level {level}"),
            TriggerEvent::RevealFirstDraw => self.reveals_first_draw(trigger),
            TriggerEvent::RevealFirstDrawOnYourTurn | TriggerEvent::RevealFirstDrawEachTurn => {
                self.reveals_first_draw_on_your_turn(trigger)
            }
            TriggerEvent::Miracle => "when you reveal this card this way".to_owned(),
            TriggerEvent::HauntedCreatureDies => {
                "when the creature this card haunts dies".to_owned()
            }
            TriggerEvent::PutIntoGraveyardByResolving => {
                "when this spell card is put into a graveyard after resolving".to_owned()
            }
            TriggerEvent::Room(_) => "when you move your venture marker into this room".to_owned(),
            TriggerEvent::Chapter { first, last } => {
                (first..=last).map(roman).collect::<Vec<_>>().join(", ")
            }
            TriggerEvent::Enters
            | TriggerEvent::EntersFrom(_)
            | TriggerEvent::EntersFromOrCastFrom(_)
            | TriggerEvent::EntersUntapped
            | TriggerEvent::EntersUnplayed
            | TriggerEvent::EntersFromOutsideHand
            | TriggerEvent::EntersCounting(_)
            | TriggerEvent::EntersAttacking
            | TriggerEvent::Dies
            | TriggerEvent::DiesOrExiled
            | TriggerEvent::DiesOrPutIntoCommandZone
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
            | TriggerEvent::BecomesTargetOfSpellPermanentOf(_)
            | TriggerEvent::PhasesIn
            | TriggerEvent::PhasesOut
            | TriggerEvent::BecomesTargetOfSpellOrAbility
            | TriggerEvent::BecomesTargetOfBackupAbility
            | TriggerEvent::BecomesTargetOfAbilityOf(_)
            | TriggerEvent::BecomeTargetOfActivatedAbility
            | TriggerEvent::AbilityTargetingOnly
            | TriggerEvent::EntersTransformed
            | TriggerEvent::Mutates
            | TriggerEvent::Exploits
            | TriggerEvent::ExploitsMatching(_)
            | TriggerEvent::Trains
            | TriggerEvent::Evolves
            | TriggerEvent::Mentors
            | TriggerEvent::DealsDamage { .. }
            | TriggerEvent::TurnedFaceUp
            | TriggerEvent::Transforms
            | TriggerEvent::EntersOrTransformsInto
            | TriggerEvent::BecomesMonstrous
            | TriggerEvent::BecomesRenowned
            | TriggerEvent::Fights
            | TriggerEvent::Destroyed
            | TriggerEvent::BecomesPlotted
            | TriggerEvent::BecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlocked { .. }
            | TriggerEvent::BlocksOrBecomesBlockedOnce
            | TriggerEvent::BecomesBlockedByAtLeast(_)
            | TriggerEvent::AttacksWith(_)
            | TriggerEvent::AttacksWithOther(_)
            | TriggerEvent::AttacksWithAtLeast(..)
            | TriggerEvent::AttacksAndIsntBlocked
            | TriggerEvent::BecomesTapped
            | TriggerEvent::BecomesTappedNotAttacking
            | TriggerEvent::DealtExcessNoncombatDamage
            | TriggerEvent::DealtExcessDamage
            | TriggerEvent::BecomesUntapped
            | TriggerEvent::BecomesUnattached
            | TriggerEvent::BecomesAttached { .. }
            | TriggerEvent::EntersAttached(_)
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
            // "Whenever you sacrifice another creature".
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
            TriggerEvent::IsDealtDamage { to, dealing } => {
                self.dealt_damage_text(trigger, to, dealing)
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
            TriggerEvent::DamagePreventedTo(players) => self.damage_prevented_text(players),
            TriggerEvent::LastCounterRemoved(kind) | TriggerEvent::CountersRemoved(kind) => {
                self.counters_removed_text(trigger, kind)
            }
            TriggerEvent::PlayerAttacks(declared) => self.player_attacks_text(trigger, declared),
            // A turn's second main phase is its first postcombat one.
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
            TriggerEvent::MainPhase => self.main_phase_text(trigger),
            TriggerEvent::SacrificedWhileCasting(with) => {
                self.sacrificed_while_casting(trigger, with)
            }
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
            TriggerEvent::PutOntoBattlefieldBy => {
                self.puts_onto_battlefield_text(trigger, &player_verb("put"))
            }
            TriggerEvent::PlaysExiledWithThis => {
                format!(
                    "when {} a card exiled with {}",
                    player_verb("play"),
                    self.this
                )
            }
            // Each play that the permission before this ability allowed, or only some of them.
            TriggerEvent::PlaysThisWay if matches!(trigger.subject, Subject::A(Filter::Any)) => {
                format!(
                    "when {} do",
                    if trigger.whose == Players::You {
                        "you"
                    } else {
                        "they"
                    }
                )
            }
            TriggerEvent::PlaysThisWay => format!(
                "{} this way",
                self.cast_trigger_text(trigger, &player_verb("cast"), None)
                    .replacen("whenever", "when", 1)
            ),
            // "Whenever a player kicks a spell": casting it with its kicker paid (CR 702.33d).
            TriggerEvent::Casts if is_each_players_kick(trigger) => {
                format!("whenever {} a spell", player_verb("kick"))
            }
            TriggerEvent::Casts => (self.cast_if_it_targets_others(trigger, &player_verb("cast")))
                .unwrap_or_else(|| self.cast_trigger_text(trigger, &player_verb("cast"), None)),
            TriggerEvent::CastsFrom(zone) => {
                self.cast_trigger_text(trigger, &player_verb("cast"), Some(zone))
            }
            TriggerEvent::CastUsingTeamwork => format!(
                "{} using teamwork",
                self.cast_trigger_text(trigger, &player_verb("cast"), None)
            ),
            TriggerEvent::PlaysFrom { from, kind } => self.plays_from_text(
                trigger,
                from,
                kind,
                &player_verb("play"),
                &player_verb("cast"),
            ),
            TriggerEvent::CastsOrCopies => self.cast_or_copy_text(trigger, &who, third),
            TriggerEvent::Copies => self.cast_trigger_text(trigger, &player_verb("copy"), None),
            TriggerEvent::ReturnedByThis => self.returned_by_this_text(trigger),
            TriggerEvent::YouBecomeTargetOfSpellOrAbility
            | TriggerEvent::YouBecomeTargetOfSpell => self.you_become_target(trigger),
            TriggerEvent::PlayerOrPermanentBecomesTargetOfAbility => {
                format!(
                    "whenever a player or permanent {}",
                    self.becomes_target(trigger)
                )
            }
            TriggerEvent::PutOntoStack => {
                "whenever a spell or ability is put onto the stack".to_owned()
            }
            TriggerEvent::ChoosesTargets => {
                format!("whenever {} one or more targets", player_verb("choose"))
            }
            TriggerEvent::CommitsCrime => format!("whenever {} a crime", player_verb("commit")),
            TriggerEvent::Acts(acts) => self.acts_trigger_text(trigger, acts, &who, third),
            TriggerEvent::Mana(event) => {
                self.mana_event_text(trigger, event, (&who, third), &player_verb("tap"))
            }
            TriggerEvent::Taps => self.taps_trigger_text(trigger, &player_verb("tap")),
            TriggerEvent::RingTempts => format!("whenever the Ring tempts {who}"),
            TriggerEvent::ChoosesRingBearer => super::ring::chosen(&player_verb("choose"), third),
            TriggerEvent::UnlocksDoor => format!("when {} this door", player_verb("unlock")),
            TriggerEvent::FullyUnlocksRoom => {
                format!("whenever {} a Room", player_verb("fully unlock"))
            }
            TriggerEvent::Discards | TriggerEvent::DiscardedByOpponent => {
                self.discards_text(trigger, &player_verb("discard"))
            }
            TriggerEvent::PutIntoLibrary => self.put_into_library_text(trigger),
            TriggerEvent::PutIntoCommandZone => self.put_into_command_zone_text(trigger),
            TriggerEvent::VotingFinished => "whenever players finish voting".to_owned(),
            TriggerEvent::OpenedAttraction => {
                format!("whenever {} an Attraction", player_verb("open"))
            }
            // The ability of an Attraction itself is written "Visit — " and its effect.
            TriggerEvent::Visited if trigger.is_this(TriggerEvent::Visited) => "visit".to_owned(),
            // "For as long as that Attraction is on the battlefield, whenever you visit it".
            TriggerEvent::Visited if let Subject::Carried(filter) = trigger.subject => {
                let that = self.carried_subject(filter);
                format!(
                    "for as long as {that} is on the battlefield, whenever {} it",
                    player_verb("visit")
                )
            }
            TriggerEvent::Visited => format!("whenever {} an Attraction", player_verb("visit")),
            TriggerEvent::VisitRoll => {
                let whose = if trigger.whose == Players::You {
                    "your"
                } else {
                    "their"
                };
                format!("whenever {} to visit {whose} Attractions", player_verb("roll"))
            }
            TriggerEvent::ClaimedPrize => {
                format!("whenever {} the prize of an Attraction", player_verb("claim"))
            }
            TriggerEvent::MillsBatch => {
                let cards = trigger
                    .is_of_some_cards_milled()
                    .then(|| self.batched_subject(trigger, Kind::Card(None)))
                    .flatten()
                    .unwrap_or_else(|| "one or more cards".to_owned());
                format!("whenever {} {cards}", player_verb("mill"))
            }
            TriggerEvent::PutIntoGraveyard { .. }
            | TriggerEvent::PutIntoGraveyardFrom(_)
            | TriggerEvent::ReturnedFromGraveyardToHand
            | TriggerEvent::LeavesGraveyard => self.graveyard_trigger_text(trigger),
            TriggerEvent::PutIntoExile { from } => self.exile_trigger_text(trigger, from),
            TriggerEvent::Exactly(exact) => self.exact_text(trigger, exact),
            TriggerEvent::ExiledFromLibrary { by } => {
                let whose = self.zone_owner(trigger.whose);
                let cause = self.caused_by_text(by);
                format!(
                    "whenever {cause} causes one or more cards to be exiled from {whose} library"
                )
            }
            TriggerEvent::ExiledFromHandOrByYou => {
                "whenever one or more cards are put into exile from your hand or a spell or ability \
                 you control exiles one or more permanents from the battlefield"
                    .to_owned()
            }
            TriggerEvent::PermanentOrCardPutIntoExile { from } => {
                self.exile_of_either_text(trigger, from)
            }
            TriggerEvent::Draws(draws) => {
                let card = drawn_card(draws, trigger.whose);
                format!("whenever {} {card}", player_verb("draw"))
            }
            TriggerEvent::WinsCoinFlip => format!("whenever {} a coin flip", player_verb("win")),
            TriggerEvent::LosesCoinFlip => format!("whenever {} a coin flip", player_verb("lose")),
            TriggerEvent::CumulativeUpkeepPaid => {
                if trigger.whose == Players::You {
                    format!("whenever you pay {}'s cumulative upkeep", self.this)
                } else {
                    format!("whenever {}'s cumulative upkeep is paid", self.this)
                }
            }
            TriggerEvent::CumulativeUpkeepUnpaid => {
                let not = if third { "doesn't" } else { "don't" };
                format!("when {who} {not} pay {}'s cumulative upkeep", self.this)
            }
            TriggerEvent::RolledDice | TriggerEvent::DiceKept => {
                super::dice::rolled(&player_verb("roll"), None)
            }
            TriggerEvent::RolledNatural(n) => super::dice::rolled(&player_verb("roll"), Some(n)),
            TriggerEvent::NaturalMaximum => {
                format!(
                    "whenever {} a die's highest natural result",
                    player_verb("roll")
                )
            }
            TriggerEvent::RolledAtLeast(n) => {
                format!("whenever {} a {n} or higher", player_verb("roll"))
            }
            TriggerEvent::RolledValue(n) => {
                let result = super::dice::a_result(n.into());
                format!("whenever {} {result}", player_verb("roll"))
            }
            TriggerEvent::RolledDieInRange { min, max } => {
                let rolls = player_verb("roll");
                super::dice::rolled_in_range(&rolls, min, max)
            }
            TriggerEvent::RolledNthDie(n) => {
                let whose = if trigger.whose == Players::You {
                    "your"
                } else {
                    "their"
                };
                format!(
                    "whenever {} {whose} {} die each turn",
                    player_verb("roll"),
                    super::words::ordinal(n)
                )
            }
            TriggerEvent::RollsDie => format!("whenever {} a die", player_verb("roll")),
            TriggerEvent::GainsLife => format!("whenever {} life", player_verb("gain")),
            TriggerEvent::GainsLifeFromSpell(filter) => self.life_from_spell_text(filter, &who),
            TriggerEvent::LosesLife => format!("whenever {} life", player_verb("lose")),
            TriggerEvent::LosesExactLife(n) => self.loses_exact_life_text(trigger, n),
            TriggerEvent::OpponentsLostLifeTogether => {
                "whenever one or more opponents lose life".to_owned()
            }
            // Several opponents may lose, one after another.
            TriggerEvent::PlayerLoses
                if matches!(trigger.whose, Players::EachOpponent | Players::EachPlayer) =>
            {
                format!("whenever {} the game", player_verb("lose"))
            }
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
            // "When a player other than this creature's owner controls it".
            TriggerEvent::State(&Condition::Is(
                Objects::This,
                Filter::Not(Filter::OwnedByController),
            )) => format!("when a player other than {}'s owner controls it", self.this),
            TriggerEvent::State(condition) if let Some(&filter) = others_present(condition) => {
                let others = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
                format!("whenever one or more other {others} are on the battlefield")
            }
            TriggerEvent::State(&condition) => format!("when {}", self.condition(condition)),
            // Its condition is the instruction's that makes it trigger (`Ctx::reflexive`).
            // Said by `Ctx::paid_action`, which has no event.
            TriggerEvent::PaidAction => String::new(),
            TriggerEvent::Reflexive => (self.triggering_mana()).map_or_else(
                || "when you do".to_owned(),
                |rider| self.mana_spent_on(rider),
            ),
            TriggerEvent::Takes(designation) => {
                let ((base, _), words) = super::conditions::taking(designation);
                format!("whenever {} {words}", player_verb(base))
            }
            TriggerEvent::OpponentsHitTogether => {
                "whenever your opponents are dealt combat damage".to_owned()
            }
            TriggerEvent::CombatDamageToPlayersTogether(filter) => {
                let creatures = self.noun(*filter, Kind::Permanent).plural(Kind::Permanent);
                let players = match trigger.whose {
                    Players::EachOpponent => "one or more opponents",
                    Players::EachPlayer => "one or more players",
                    _ => &who,
                };
                format!("whenever one or more {creatures} deal combat damage to {players}")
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
                // One controller's creatures at a time, whom the effect calls "that opponent".
                let creatures = if self.opponents_creatures_hit_you() {
                    creatures.replacen("your opponents control", "an opponent controls", 1)
                } else {
                    creatures
                };
                if self.is_taken_by_attacker() {
                    return "whenever you're dealt combat damage".to_owned();
                }
                let this_turn = trigger.until == Some(Duration::EndOfTurn);
                let names_that_player = self.ability.is_some_and(|ability| {
                    let mut named = false;
                    ability.walk(&mut |node| {
                        named |= matches!(node, crate::Node::Players(Players::ThatPlayer));
                    });
                    named
                });
                let recipient = match (this_turn, trigger.whose) {
                    (true, Players::EachPlayer) if !names_that_player => "one or more players",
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
                    && creatures.contains(" with power")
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
}

/// Whether `trigger` is exactly "Whenever a player kicks a spell": every kicked spell of every
/// player, with nothing else asked of it. "Whenever you cast a kicked spell" has its own words.
pub(super) fn is_each_players_kick(trigger: &Trigger) -> bool {
    trigger.whose == Players::EachPlayer
        && matches!(trigger.subject, Subject::A(Filter::WasKicked))
        && trigger.cast_number.is_none()
        && !trigger.this_turn
}

/// The permanents that a state trigger waits for, where it says "whenever one or more other
/// [permanents] are on the battlefield".
pub(in crate::render) const fn others_present(condition: &Condition) -> Option<&Filter> {
    if let Condition::Compare(
        Amount::Count(Objects::Other(Objects::All {
            zone: crate::Zone::Battlefield,
            filter,
        })),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ) = condition
    {
        Some(filter)
    } else {
        None
    }
}
