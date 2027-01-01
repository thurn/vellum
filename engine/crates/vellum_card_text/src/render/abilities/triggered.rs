//! Triggered ability phrasing: the trigger lead, its intervening "if", and when the lead
//! already names this object so its instructions say "it".

use super::super::Ctx;
use super::said::returns_itself;
use super::{BURIED, entry, removes_its_source};
use crate::ability::{Ability, Behavior};
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, PaidAmount};
use crate::trigger::{Subject, TriggerEvent};
use vellum_card::CounterEffect;

/// The sentences that say how often a triggered ability triggers or acts.
fn say_trigger_limits(ability: &Ability, clauses: &mut Vec<String>) {
    if ability.is_once_each_turn() {
        clauses.push("This ability triggers only once each turn".to_owned());
    }
    if ability.limit() == crate::Limit::Once {
        clauses.push("This ability triggers only once".to_owned());
    }
    if ability.limit() == crate::Limit::TwiceEachTurn {
        clauses.push("This ability triggers only twice each turn".to_owned());
    }
    if ability.limit() == crate::Limit::DoOnceEachTurn {
        // Said of the action, before a sentence about what the action revealed.
        let after = (clauses.iter())
            .position(|clause| clause.starts_with("whenever you reveal "))
            .unwrap_or(clauses.len());
        clauses.insert(after, "Do this only once each turn".to_owned());
    }
}

/// "Draw a card if your life total is greater than your starting life total.": the "if" of a
/// trigger's whole effect, asked only as it resolves, follows the instruction. An "if" that
/// follows the trigger event is the intervening one instead
/// ([CR 603.4](https://yawgatog.com/resources/magic-rules/#R6034)): "A triggered ability may
/// read “When/Whenever/At [trigger event], if [condition], [effect].”" An "Otherwise" that does
/// the same thing as the instruction keeps the "if" first.
fn resolution_if_last(body: Behavior, clauses: &mut [String]) {
    let Behavior::Data(Effect::If {
        condition: condition @ (Condition::Compare(..) | Condition::Is(..)),
        then,
        otherwise,
    }) = body
    else {
        return;
    };
    // "If five or more mana was spent to cast that spell, ... instead" keeps its "if" first.
    if matches!(
        condition,
        Condition::Compare(Amount::Paid(PaidAmount::ManaSpent(_)), ..)
    ) {
        return;
    }
    let other = otherwise.is_some_and(|otherwise| {
        std::mem::discriminant(*then) != std::mem::discriminant(otherwise)
    });
    // The sentence about a copy's targets follows the instruction that copies.
    let retargets = otherwise.is_none()
        && matches!(clauses, [_, targets] if targets.starts_with("you may choose new targets for "));
    if clauses.len() != 1 + usize::from(other || retargets) || otherwise.is_some() != other {
        return;
    }
    let Some(first) = clauses.first_mut() else {
        return;
    };
    let Some((condition, instruction)) = first
        .strip_prefix("if ")
        .and_then(|rest| rest.split_once(", "))
    else {
        return;
    };
    // A pronoun would come before what it names, except the "it" of "When you cast this
    // spell, copy it", which is the spell the lead has named.
    let pronoun = !(retargets && instruction == "copy it")
        && instruction
            .split(' ')
            .any(|word| matches!(word, "it" | "its" | "them" | "instead"));
    if !pronoun && !instruction.contains(',') {
        *first = format!("{instruction} if {condition}");
    }
}

/// Whether an intervening "if" about this object leaves "it" for the instruction after: "At the
/// beginning of your draw step, if this artifact is tapped, it deals 1 damage to you", "if Katara
/// is tapped, put a +1/+1 counter on her", "if Hydro-Man is a creature, he gets +1/+1 until end
/// of turn."
const fn condition_names_this(ability: &Ability) -> bool {
    matches!(ability.condition(), Some(Condition::Is(Objects::This, _)))
        && matches!(
            ability.body(),
            Behavior::Data(
                Effect::DealDamage { .. }
                    | Effect::AddCounters {
                        objects: Objects::This,
                        ..
                    }
                    | Effect::Modify {
                        objects: Objects::This,
                        ..
                    }
            )
        )
}

impl Ctx {
    pub(super) fn trigger_lead(&mut self, trigger: &crate::Trigger, ability: &Ability) -> String {
        let mut lead = self.trigger_text(trigger);
        if entry::enters_or_attacks(trigger) {
            lead = format!("whenever {} enters or attacks", self.this);
        } else if let Some(both) = self
            .either_of_two_verbs(trigger)
            .or_else(|| self.transforms_or_enters_transformed(trigger))
            .or_else(|| self.enters_or_becomes_target(trigger))
            .or_else(|| self.you_or_a_permanent_becomes_target(trigger))
        {
            lead = both;
        } else {
            let several = trigger.events().nth(2).is_some();
            for other in trigger.events().skip(1) {
                let said = self.trigger_text(other);
                if super::super::acts::join_next(trigger, &mut lead, &said) {
                    continue;
                }
                // "Whenever you cast an instant or sorcery spell or activate an ability".
                if super::super::acts::casts_or_activates(trigger)
                    && let Some(rest) = said.strip_prefix("whenever you ")
                {
                    lead.push_str(" or ");
                    lead.push_str(rest);
                    continue;
                }
                // "Whenever a creature dies or a creature card is put into a graveyard from a
                // library": two ways into a graveyard share one "whenever".
                match said.strip_prefix("whenever ") {
                    Some(rest)
                        if trigger.event == TriggerEvent::Dies
                            && matches!(
                                other.event,
                                TriggerEvent::PutIntoGraveyard { .. }
                                    | TriggerEvent::PutIntoGraveyardFrom(_)
                                    | TriggerEvent::LeavesGraveyard
                            )
                            && lead.starts_with("whenever ") =>
                    {
                        lead.push_str(if several { ", or " } else { " or " });
                        lead.push_str(rest);
                    }
                    // "Whenever an artifact becomes tapped or a player activates an artifact's
                    // ability without {T} in its activation cost".
                    Some(rest)
                        if trigger.event == TriggerEvent::BecomesTapped
                            && matches!(other.event, TriggerEvent::Acts(acts)
                                if acts.is_only(crate::Act::ActivatesWithoutTap)) =>
                    {
                        lead.push_str(" or ");
                        lead.push_str(rest);
                    }
                    // "When this creature becomes untapped or you lose control of this creature".
                    _ if trigger.waits_on_its_source()
                        && let Some(rest) = said.strip_prefix("when ") =>
                    {
                        lead.push_str(" or ");
                        lead.push_str(rest);
                    }
                    _ => {
                        lead.push_str(" and ");
                        lead.push_str(&said);
                    }
                }
            }
        }
        // "At the beginning of each player's upkeep, this artifact deals 1 damage to that
        // player": Oracle text says whose step it is when the effect refers to that player.
        if super::super::triggers::names_the_steps_player(ability) {
            lead = lead.replacen("each ", "each player's ", 1);
        }
        // "At the beginning of the end step, sacrifice this creature": an ability that takes
        // its own object away happens once, and Oracle text says "the" end step.
        if super::super::turn_points::takes_itself_away_once(ability) {
            lead = lead.replacen("of each end step", "of the end step", 1);
        }
        if ability.limit() == crate::Limit::FirstTimeEachTurn {
            lead.push_str(" for the first time each turn");
        }
        // "When you cast a spell, return this creature": the ability removes its source, so
        // it happens once.
        // "When enchanted creature leaves the battlefield": its Aura leaves with it.
        let loses_host = matches!(
            (trigger.event, trigger.subject),
            (TriggerEvent::Leaves, Subject::AttachedTo)
        );
        // "Whenever a player cycles a card, return this creature" keeps "whenever".
        let cycles = matches!(trigger.event, TriggerEvent::Cycles);
        // "When enchanted creature is dealt damage, destroy it": it happens once.
        if (removes_its_source(ability.body()) && !cycles
            || (self.in_graveyard
                && trigger.event == TriggerEvent::Casts
                && matches!(
                    ability.body(),
                    Behavior::Data(Effect::Sequence([Effect::Exile(Objects::This), ..]))
                ))
            || loses_host
            || super::super::triggers::destroys_damaged_host(trigger, &ability.body()))
            && let Some(rest) = lead.strip_prefix("whenever ")
        {
            lead = format!("when {rest}");
        }
        // "At the beginning of your upkeep, if this card is in your graveyard, you may pay
        // {2}{G}. If you do, return it to your hand": the condition has said where the card
        // is, so the return doesn't say it again. The words come only from the condition, so
        // a definition that never re-checks it (CR 603.4) doesn't render them.
        self.said_buried = ability.condition() == Some(&BURIED)
            && self.in_graveyard
            // "If this creature is in your graveyard, you may return it to your hand", where the
            // cards that trigger on a step repeat "from your graveyard".
            && (!returns_itself(ability.body()) || trigger.is_of_milled_cards());
        self.trigger_condition(lead, ability)
    }

    /// A triggered ability's clauses ([CR 603.1](https://yawgatog.com/resources/magic-rules/#R6031)):
    /// "Triggered abilities have a trigger condition and an effect. They are written as
    /// '[When/Whenever/At] [trigger condition or event], [effect]. [Instructions (if
    /// any).]'"
    pub(in crate::render) fn triggered(&mut self, ability: &Ability) -> Vec<String> {
        let Some(trigger) = ability.trigger() else {
            return self.body(ability.body());
        };
        if let Some(clauses) = self.blocker_of_one_changed(ability) {
            return clauses;
        }
        let lead = self.trigger_lead(trigger, ability);
        self.this_is_it = lead_names_this(trigger, ability);
        self.it_next
            .set(Self::lead_names_the_actor(trigger, ability));
        let mut clauses = self.body(ability.body());
        // "When they do, exile the top card of their library."
        if matches!(trigger.event, TriggerEvent::PlaysThisWay) {
            for clause in &mut clauses {
                *clause = clause.replace("that player's", "their");
            }
        }
        self.this_is_it = false;
        self.it_next.set(false);
        if ability.condition().is_none() {
            resolution_if_last(ability.body(), &mut clauses);
        }
        let lead_said = lead.clone();
        match clauses.first_mut() {
            Some(first)
                if matches!(trigger.subject, Subject::Carried(_))
                    && matches!(ability.body(), Behavior::Data(Effect::Earthbend { .. })) =>
            {
                *first = format!("{lead}, you {}", super::super::words::uncapitalized(first));
            }
            Some(first) => {
                *first = format!("{lead}, {}", super::super::words::uncapitalized(first));
            }
            None => clauses.push(lead),
        }
        // "That player chooses target player who ...": no instruction names that target, so the
        // words that say who chooses it come first.
        if let Some(chosen) = self.their_opponent_chosen(ability.targets())
            && let Some(first) = clauses.first_mut()
            && let Some(rest) = first.strip_prefix(&format!("{lead_said}, "))
        {
            let mut rest = super::super::words::capitalized(rest);
            // "The first player may": the player whose upkeep it is, now that the text has
            // named a second one.
            let compares = |spec: &crate::TargetSpec| {
                matches!(
                    spec.chosen_by_carried,
                    Some(
                        crate::CarriedChoice::OpponentsWithMore(_)
                            | crate::CarriedChoice::OpponentsWithFewer(_)
                    )
                )
            };
            if ability.targets().iter().any(compares) {
                rest = rest.replacen("That player may", "The first player may", 1);
            }
            *first = format!("{lead_said}, {chosen}. {rest}");
        }
        say_trigger_limits(ability, &mut clauses);
        if ability.condition_at_trigger_only() && ability.condition() == Some(&Condition::EMINENT) {
            let this = &self.this;
            clauses.push(format!(
                "this ability triggers only if {this} is in the command zone or on the battlefield"
            ));
        }
        // The trigger has said where the card is, so what moves it need not.
        if self.said_buried {
            for clause in &mut clauses {
                *clause = clause.replace(" from your graveyard on top of ", " on top of ");
            }
        }
        clauses
    }
}

/// Whether the words before a triggered ability's instructions have named the object it is on, so
/// that the instructions call it "it".
fn lead_names_this(trigger: &crate::Trigger, ability: &Ability) -> bool {
    // A state trigger about the object names it, so its instructions say "it": "When
    // Dark Depths has no ice counters on it, sacrifice it." An intervening paid-cost
    // condition on this object also refers to it as "it" when the body immediately deals
    // damage: "When this creature enters, if it was kicked with its {R} kicker, it deals 2
    // damage to any target."
    matches!(
        trigger.event,
        TriggerEvent::State(&Condition::Compare(Amount::Counters(Objects::This, _), ..))
    ) || (matches!(trigger.subject, Subject::This)
        && matches!(ability.condition(), Some(Condition::Paid(_)))
        && matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. })))
        // "Whenever this creature attacks while you don't control another Dinosaur, put a
        // stun counter on it."
        || (matches!(trigger.subject, Subject::This)
            && matches!(
                ability.condition(),
                Some(Condition::Compare(
                    Amount::Count(Objects::Other(_)),
                    Comparison::Equal,
                    Amount::Fixed(0)
                ))
            )
            && matches!(
                ability.body(),
                Behavior::Data(Effect::AddCounters {
                    objects: Objects::This,
                    ..
                })
            ))
        // "Whenever this creature is dealt damage, it deals that much damage to any target."
        || (matches!(trigger.subject, Subject::This)
            && matches!(
                trigger.event,
                TriggerEvent::IsDealtDamage { .. } | TriggerEvent::IsDealtDamageAtLeast(_)
            ))
        // A trigger for damage this creature deals has already named the creature.
        || (matches!(trigger.subject, Subject::This)
            && matches!(trigger.event, TriggerEvent::DealsDamage { .. })
            && matches!(
                ability.body(),
                Behavior::Data(Effect::Counters(CounterEffect::RemoveCounters {
                    objects: Objects::This,
                    ..
                }))
            ))
        // "Whenever this creature becomes the target of a spell or ability you control for
        // the first time each turn, put a +1/+1 counter on it." Damage the object deals
        // names it again: "Whenever Bonecrusher Giant becomes the target of a spell,
        // Bonecrusher Giant deals 2 damage to that spell's controller."
        || (matches!(trigger.subject, Subject::This)
            && !matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. }))
            && matches!(
                trigger.event,
                TriggerEvent::BecomesTarget
                    | TriggerEvent::BecomesTargetOfSpell
                    | TriggerEvent::BecomesTargetOfSpellOf(_)
                    | TriggerEvent::BecomesTargetOfSpellOrAbility
                    | TriggerEvent::BecomesTargetOfBackupAbility
                    | TriggerEvent::BecomesTargetOfAbilityOf(_)
                    | TriggerEvent::AbilityTargetingOnly
            ))
        // "Whenever this creature blocks, it gets +1/+1 until end of turn."
        || (matches!(trigger.subject, Subject::This)
            && matches!(trigger.event, TriggerEvent::Blocks { what: None }))
        // "When this creature enters, if tribute wasn't paid, it gains haste until end of
        // turn."
        || (matches!(trigger.subject, Subject::This)
            && matches!(ability.condition(), Some(Condition::TributeNotPaid))
            && matches!(
                ability.body(),
                Behavior::Data(Effect::Modify {
                    objects: Objects::This,
                    ..
                })
            ))
        // "Whenever this creature attacks, you may pay 2 life. If you do, it gains flying
        // until end of turn."
        || (matches!(trigger.subject, Subject::This)
            && matches!(trigger.event, TriggerEvent::Attacks)
            && matches!(
                ability.body(),
                Behavior::Data(Effect::Sequence([Effect::MayPay { .. }, Effect::If { .. }]))
            ))
        // "Whenever this creature attacks, it deals damage to defending player equal to ..."
        || (matches!(trigger.subject, Subject::This)
            && matches!(trigger.event, TriggerEvent::Attacks)
            && matches!(ability.body(), Behavior::Data(Effect::DealDamage { .. })))
        || (condition_names_this(ability) && ability.condition() != Some(&Condition::EMINENT))
        // "When this Spacecraft enters, it deals damage equal to ...", and "When this
        // creature dies, it deals damage equal to its power ...", where no intervening "if"
        // has called it "it" already.
        || (matches!(trigger.subject, Subject::This)
            && matches!(trigger.event, TriggerEvent::Enters | TriggerEvent::Dies)
            && ability.condition().is_none()
            && matches!(
                ability.body(),
                Behavior::Data(
                    Effect::DealDamage { .. }
                        | Effect::Sequence([Effect::DealDamage { .. }, ..])
                )
            ))
        || matches!(ability.body(), Behavior::Data(effect) if super::super::triggers::names_itself_again(trigger, ability, effect))
        // "When this creature enters, it connives."
        || (matches!(trigger.subject, Subject::This)
            && super::super::keyword_effects::names_itself(&ability.body()))
        // A self enters trigger has already named the permanent receiving X counters.
        || (matches!(trigger.subject, Subject::This)
            && trigger.event == TriggerEvent::Enters
            && matches!(
                ability.body(),
                Behavior::Data(Effect::Sequence([
                    Effect::AddCounters {
                        objects: Objects::This,
                        count: Amount::X,
                        ..
                    },
                    ..
                ]))
            ))
}
