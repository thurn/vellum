//! Templates for instructions about turns and what happens later in them: a delayed
//! triggered ability, an extra turn, phase or step, an emblem, and control of a player's turn.

use super::Ctx;
use crate::ability::Behavior;
use crate::continuous::Duration;
use crate::definition::CardDef;
use crate::effect::build::exists;
use crate::effect::{Amount, Bring, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::index::AbilityIx;
use crate::trigger::{Subject, TriggerEvent};
use crate::{TurnPhase, Types, Zone};
use vellum_card::{CounterEffect, TurnEffect};

/// "If you haven't cast it", of the exiled card a delayed ability carries: a card that was cast is
/// no longer in exile.
const NOT_CAST: Condition = exists(&Objects::All {
    zone: Zone::Exile,
    filter: Filter::OneOf(&Objects::Carried),
});

/// "Return that exiled card to the battlefield ... If you do, return the other exiled cards to the
/// battlefield under their owner's control attached to that permanent.": how an ability that returns a
/// card with the counters noted for it names the cards exiled this way.
fn name_the_exiled(clauses: &mut [String], this: &str) {
    let waits = format!("when {this} becomes untapped or {this} leaves the battlefield");
    let said = format!("when {this} leaves the battlefield or becomes untapped");
    for clause in clauses {
        *clause = clause
            .replacen(&waits, &said, 1)
            .replacen(
                " tapped under its owner's control",
                " under its owner's control tapped",
                1,
            )
            .replacen("return that card", "return that exiled card", 1)
            .replacen("other cards exiled this way", "other exiled cards", 1)
            .replacen("their owners' control", "their owner's control", 1)
            .replacen("attached to that creature", "attached to that permanent", 1);
    }
}

/// "At the beginning of the next end step, if you haven't cast it, return it to its owner's hand",
/// of an ability whose condition is [`NOT_CAST`].
fn if_not_cast(clauses: &mut [String]) {
    let Some(last) = clauses.last_mut() else {
        return;
    };
    if let Some(action) = last.strip_suffix(" at the beginning of the next end step") {
        *last = format!("at the beginning of the next end step, if you haven't cast it, {action}");
    }
}

impl Ctx {
    /// "For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that
    /// creature at the beginning of the next end step": a delayed ability for each permanent.
    pub(super) fn per_counter_put(&self, index: u8) -> Vec<String> {
        let delayed = (self.face).and_then(|face| face.abilities.get(usize::from(index)));
        let text = delayed.and_then(|delayed| match delayed.body() {
            Behavior::Data(&Effect::Counters(CounterEffect::RemoveCounters {
                objects: Objects::Carried,
                kind: Some(kind),
                count: Amount::Carried,
                up_to: false,
            })) => {
                let kind = kind.name();
                Some(format!(
                    "for each {kind} counter you put on a creature this way, remove a {kind} \
                     counter from that creature at the beginning of the next end step"
                ))
            }
            _ => None,
        });
        vec![text.unwrap_or_else(|| "[delayed ability]".to_owned())]
    }

    /// A delay that refers to the tokens the previous instruction created.
    pub(super) fn delay_for_tokens(&mut self, ability: AbilityIx, count: Amount) -> Vec<String> {
        self.delay(
            ability,
            Some(Objects::Those),
            Some(count != Amount::Fixed(1)),
        )
    }

    /// The delayed triggered ability an [`Effect::Delay`] makes, from its face. One about a target
    /// chosen for it alone says so first: "Choose target creature an opponent controls. Whenever you
    /// attack this turn, ...".
    pub(super) fn delay(
        &mut self,
        ability: AbilityIx,
        object: Option<Objects>,
        tokens: Option<bool>,
    ) -> Vec<String> {
        let Some(delayed) = self
            .face
            .and_then(|face| face.abilities.get(ability.index()))
        else {
            return vec!["[delayed ability]".to_owned()];
        };
        if object == Some(Objects::And(&Objects::Carried, &Objects::TriggeredOn))
            && let Some(clauses) = self.destroyed_after_a_block(delayed)
        {
            return clauses;
        }
        // The spell chooses the object now. The delayed trigger can have separate
        // targets that are chosen only when the event happens.
        // "Choose target Wall creature. At this turn's next end of combat, destroy all creatures
        // that were blocked by that creature this turn": the target is never acted on, only
        // named by what is in a block with it.
        let only_in_a_block = matches!(
            delayed.body(),
            Behavior::Data(&Effect::Destroy {
                objects: Objects::Matching(
                    &Objects::BlockedOrWasBlockedByThisTurn(&Objects::Carried),
                    _,
                ),
                ..
            })
        );
        let target = if let Some(Objects::Target(spec)) = object
            && (delayed.trigger().is_some_and(|t| {
                matches!(t.subject, crate::Subject::Carried(_)) || attacks_later(t)
            }) || only_in_a_block && self.mentioned.get(spec.index()) != Some(&true))
        {
            self.target(spec)
        } else if let Some(Objects::And(&Objects::Target(spec), Objects::Paid(_))) = object {
            // "Choose target creature card in your graveyard. Return that card and the
            // sacrificed card ...": the target is chosen now, and named again by the return.
            self.target(spec)
        } else {
            None
        };
        // "When this creature dies, return it to the battlefield ... at the beginning of the next
        // end step": the trigger's own object is still "it".
        let died = matches!(object, Some(Objects::TriggeredOnIn(_)))
            || object == Some(Objects::TriggeredOn)
                && self.trigger.is_some_and(|t| t.event == TriggerEvent::Dies);
        let target_plural = match object {
            Some(Objects::Target(spec)) => Some(self.target_is_plural(spec)),
            _ => None,
        };
        // "Destroy that creature" of a target that a this-turn leaves ability names again.
        let leaves_this_turn = delayed
            .trigger()
            .is_some_and(|t| t.this_turn && t.event == TriggerEvent::Leaves);
        let target_plural = target_plural.filter(|_| !leaves_this_turn);
        let tokens = tokens.or(died.then_some(false)).or(target_plural);
        let saved = std::mem::replace(&mut self.carried_tokens_plural, tokens);
        let mut clauses = self.delayed(delayed);
        self.carried_tokens_plural = saved;
        if matches!(
            delayed.body(),
            Behavior::Data(Effect::Sequence([Effect::Bring(Bring::ReturnNoted(_)), ..]))
        ) {
            name_the_exiled(&mut clauses, &self.this);
        }
        if delayed.condition() == Some(&NOT_CAST) {
            if_not_cast(&mut clauses);
        }
        // "Up to two other target planeswalkers you control phase out at the beginning of the
        // next end step": the targets are named where the delayed ability acts on them.
        if let Some(Objects::Target(spec)) = object
            && matches!(
                delayed.body(),
                Behavior::Data(&Effect::PhaseOut(Objects::Carried))
            )
            && let Some(chosen) = self.target(spec)
            && let Some(first) = clauses.first_mut()
        {
            *first = first.replacen("them phases out", &format!("{chosen} phase out"), 1);
        }
        // "Whenever a creature dealt damage this way dies this turn": the delayed ability
        // watches every creature the damage was divided among, each time one dies.
        if object == Some(Objects::Those)
            && self.divides_damage()
            && delayed.trigger().is_some_and(|t| {
                t.event == TriggerEvent::Dies && t.until == Some(Duration::EndOfTurn)
            })
            && let Some(first) = clauses.first_mut()
        {
            *first = first.replacen(
                "when that creature dies",
                "whenever a creature dealt damage this way dies",
                1,
            );
        }
        if let Some(target) = &target
            && super::watched::when_unblocked(delayed, target, &mut clauses)
        {
            return clauses;
        }
        if let Some(target) = target {
            // "Choose up to two target creatures. Until your next turn, whenever either of those
            // creatures deals combat damage, ...".
            if let Some(first) = clauses.first_mut() {
                if target.contains("two target creatures") {
                    *first = first.replacen("that creature", "either of those creatures", 1);
                }
                if delayed
                    .trigger()
                    .is_some_and(|t| t.until == Some(Duration::UntilYourNextTurn))
                {
                    let said = super::words::uncapitalized(first);
                    *first = format!("until your next turn, {said}");
                }
            }
            clauses.insert(0, format!("choose {target}"));
        }
        clauses
    }

    /// [`Self::delay`] of an ability that names a `player` too, who is chosen first and is the one to
    /// act: "choose target opponent. That player puts this card from its owner's graveyard onto the
    /// battlefield under their control at the beginning of the next end step".
    pub(super) fn delay_naming(
        &mut self,
        ability: AbilityIx,
        object: Option<Objects>,
        player: Option<Players>,
    ) -> Vec<String> {
        if let Some(clause) = self.discard_returns_later(ability, object) {
            return vec![clause];
        }
        let mut clauses = self.delay(ability, object, None);
        if let Some(player) = player {
            if object.is_none() {
                let who = self.player(player);
                if let Some(first) = clauses.first_mut() {
                    *first = first.replacen("that player", &who, 1);
                }
                return clauses;
            }
            if object == Some(Objects::ExiledThisWay) {
                super::effects::name_exiled_spell(&mut clauses);
                return clauses;
            }
            let puts = "that player puts this card from its owner's graveyard onto the battlefield";
            if let Some(first) = clauses.first_mut() {
                for words in [
                    "return it to the battlefield",
                    "return this card to the battlefield",
                    "return that card to the battlefield",
                ] {
                    *first = first.replacen(words, puts, 1);
                }
                *first = first.replacen("under that player's control", "under their control", 1);
            }
            clauses.insert(0, format!("choose {}", self.player(player)));
        }
        clauses
    }

    /// Whether a spell or ability of this face divides damage among its targets.
    fn divides_damage(&self) -> bool {
        self.face.is_some_and(|face| {
            face.abilities.iter().any(|ability| {
                matches!(ability.body(), Behavior::Data(effect) if effect.any(&|e| {
                    matches!(
                        e,
                        Effect::DealDamage { amount: Amount::Divided { .. }, .. }
                    )
                }))
            })
        })
    }

    /// A delayed triggered ability made in the middle of an effect: "at the beginning of the
    /// next end step, untap up to two lands" (CR 603.7a).
    pub(super) fn delayed(&mut self, ability: &'static crate::Ability) -> Vec<String> {
        let saved = (
            self.targets,
            std::mem::take(&mut self.mentioned),
            self.trigger,
            self.subject,
            self.group,
        );
        self.begin(ability.targets(), ability.trigger());
        // A delayed ability that the card words apart is read by its own marks. Words for
        // named objects are replaced over the whole paragraph, so a wording that records
        // them is left to its own paragraph.
        let own = (self.face.and_then(|face| face.wording_of(ability)))
            .filter(|wording| wording.references().is_empty())
            .map(|wording| {
                (
                    self.wording.replace(wording),
                    std::mem::take(&mut self.joins_written),
                )
            });
        let clauses = match (ability.trigger(), ability.body()) {
            (Some(trigger), Behavior::Data(_)) if trigger.is_paid_action() => {
                self.paid_action(ability, trigger)
            }
            (Some(trigger), Behavior::Data(_)) if let Some(cost) = trigger.cancel_cost => {
                self.cancelable_delay(ability, trigger, cost)
            }
            // The time belongs to the creation of the copy. Describe how it enters separately.
            (
                Some(trigger),
                Behavior::Data(&Effect::CreateCopies {
                    player,
                    of: Objects::Carried,
                    count: Amount::Fixed(1),
                    except,
                    arrival,
                }),
            ) if matches!(trigger.event, TriggerEvent::Step(_)) && !arrival.counters.is_empty() => {
                let mut clauses = self.create_copies(
                    player,
                    Objects::Carried,
                    Amount::Fixed(1),
                    except,
                    crate::Arrival {
                        counters: &[],
                        ..*arrival
                    },
                );
                let lead = self.trigger_text(trigger);
                if let Some(last) = clauses.last_mut() {
                    *last = format!("{last} {}", super::words::uncapitalized(&lead));
                }
                clauses.push(self.token_enters_with(arrival.counters));
                clauses
            }
            (Some(trigger), Behavior::Data(effect))
                if names_carried(effect)
                    // "For as long as any of those cards remain exiled, at the beginning of ...".
                    && trigger.until != Some(Duration::WhileAnyCarriedExiled)
                    && (matches!(trigger.event, TriggerEvent::Step(_))
                        || self.carried_tokens_plural.is_some()
                            && trigger.event == TriggerEvent::Leaves
                            // "When this artifact leaves the battlefield this turn, ...".
                            && !trigger.this_turn)
                    // "Draw a card at the beginning of the next turn's upkeep."
                    || trigger.next_turn && matches!(effect, Effect::Draw { .. })
                    || self.wording.is_some_and(|wording| wording.puts_time_last()) =>
            {
                let mut clauses = self.body(ability.body());
                let lead = self.trigger_text(trigger);
                if let Some(last) = clauses.last_mut() {
                    // "Put that card onto the battlefield ... Sacrifice it when you lose control of this
                    // creature": the last sentence named the card.
                    if trigger.waits_on_its_source() {
                        *last = last.replacen("that creature", "it", 1);
                    }
                    *last = format!("{last} {}", super::words::uncapitalized(&lead));
                }
                clauses
            }
            (Some(_) | None, Behavior::Data(_) | Behavior::Custom(_)) => self.triggered(ability),
        };
        if let Some(own) = own {
            (self.wording, self.joins_written) = own;
        }
        (
            self.targets,
            self.mentioned,
            self.trigger,
            self.subject,
            self.group,
        ) = saved;
        clauses
    }

    /// Whether this delayed ability carries cards that the ability which made it exiled from
    /// the top of a library.
    pub(super) fn carries_exiled(&self) -> bool {
        let (Some(face), Some(trigger)) = (self.face, self.trigger) else {
            return false;
        };
        face.abilities.iter().any(|ability| {
            let Behavior::Data(effect) = ability.body() else {
                return false;
            };
            effect.any(&|instruction| {
                matches!(*instruction, Effect::Delay { ability, object: Some(_), .. }
                    if face.abilities.get(ability.index()).and_then(crate::Ability::trigger)
                        .is_some_and(|delayed| std::ptr::eq(delayed, trigger)))
            }) && effect.any(&|instruction| {
                matches!(
                    *instruction,
                    Effect::Exile(crate::Objects::LibraryTop { .. })
                )
            })
        })
    }

    /// What the delayed ability being written carries, as a noun: "creature" for the
    /// creature an Aura put onto the battlefield ("that creature's controller sacrifices
    /// it"), and "permanent" when no instruction of the face says what it carries.
    pub(super) fn carried_noun(&self) -> &'static str {
        match self.carried_object() {
            // "Whenever you sacrifice ... another artifact ... a copy of that artifact".
            Some(Objects::TriggeredOn) if self.has_artifact_sacrifice_trigger() => "artifact",
            Some(Objects::PutOntoBattlefieldWithThis | Objects::TriggeredOn) => "creature",
            // "Put target creature card from a graveyard onto the battlefield under your control.
            // When this creature becomes untapped ..., exile that creature."
            Some(Objects::Those)
                if (self.trigger).is_some_and(crate::Trigger::waits_on_its_source) =>
            {
                "creature"
            }
            Some(_) | None => "permanent",
        }
    }

    /// Whether the face triggers on this artifact or another one being sacrificed.
    fn has_artifact_sacrifice_trigger(&self) -> bool {
        let artifacts = Filter::Types(Types::ARTIFACT);
        self.face.is_some_and(|face| {
            (face.abilities.iter().filter_map(crate::Ability::trigger)).any(|trigger| {
                trigger.event == TriggerEvent::Sacrifices
                    && matches!(trigger.subject, Subject::ThisOr(filter) if filter == artifacts)
            })
        })
    }

    /// What the instruction that made the delayed ability being written carries to it.
    pub(super) fn carried_object(&self) -> Option<Objects> {
        let carried = std::cell::Cell::new(None);
        if let (Some(face), Some(trigger)) = (self.face, self.trigger) {
            let carries_this = |ix: AbilityIx| {
                face.abilities
                    .get(ix.index())
                    .and_then(crate::Ability::trigger)
                    .is_some_and(|delayed| std::ptr::eq(delayed, trigger))
            };
            for ability in face.abilities {
                if let Behavior::Data(effect) = ability.body() {
                    let moved_here = effect.any(&|instruction| {
                        matches!(
                            instruction,
                            Effect::Exile(Objects::This)
                                | Effect::ReturnToBattlefield(Objects::Target(_))
                        )
                    });
                    // "You may pay {3}. When you do, put a counter on that creature": the
                    // attacker a reflexive ability carries.
                    let attacker_made = (ability.trigger())
                        .is_some_and(|made| made.event == crate::TriggerEvent::Attacks);
                    effect.any(&|instruction| {
                        if attacker_made
                            && let Effect::Reflexive {
                                ability,
                                object: Some(&Objects::TriggeredOn),
                                ..
                            } = *instruction
                            && carries_this(ability)
                        {
                            carried.set(Some(Objects::TriggeredOn));
                        }
                        if let Effect::Delay {
                            ability,
                            object: Some(object),
                            ..
                        } = *instruction
                            && carries_this(ability)
                        {
                            // "Exile this creature. Return it": "those" is that one card.
                            let one = moved_here && matches!(object, Objects::Those);
                            carried.set(Some(if one { Objects::This } else { object }));
                        }
                        false
                    });
                }
            }
        }
        carried.get()
    }

    /// "Take an extra turn after this one", and the delayed ability that comes with it, such
    /// as "at the beginning of that turn's end step, you lose the game".
    pub(super) fn extra_turn(
        &mut self,
        player: Players,
        ability: Option<AbilityIx>,
    ) -> Vec<String> {
        let take_turn = self.clause(player, ("take", "takes"), |_| {
            "an extra turn after this one".to_owned()
        });
        let mut clauses = vec![take_turn];
        if let Some(trigger) = ability.and_then(|ability| {
            self.face
                .and_then(|face| face.abilities.get(ability.index()))
        }) {
            clauses.extend(self.delayed(trigger));
        }
        clauses
    }

    /// "You get an emblem with "..."".
    pub(super) fn get_emblem(&mut self, player: Players, emblem: &'static CardDef) -> Vec<String> {
        let this = self.this.clone();
        vec![self.stated(player, ("get", "gets"), |_| {
            let text = emblem_text(emblem, &this).replace('"', "'");
            format!("an emblem with \"{text}\"")
        })]
    }

    /// "You get that many additional upkeep steps after this phase"
    /// ([`TurnEffect::AdditionalStepPhases`]).
    pub(super) fn additional_step_phases(
        &mut self,
        step: crate::TurnStep,
        amount: crate::Amount,
    ) -> Vec<String> {
        let one = format!("additional {}", super::words::step_noun(step));
        vec![self.stated(Players::You, ("get", "gets"), |c| {
            let steps = c.count_of(amount, &one, &format!("{one}s"));
            format!("{steps} after this phase")
        })]
    }

    /// "Venture into the dungeon", or "you venture into Undercity" with `undercity`.
    pub(super) fn ventures(&mut self, player: Players, undercity: bool) -> Vec<String> {
        let verb = ("venture", "ventures");
        vec![if undercity {
            self.stated(player, verb, |_| "into Undercity".to_owned())
        } else {
            self.clause(player, verb, |_| "into the dungeon".to_owned())
        }]
    }

    /// The phases an [`TurnEffect::AdditionalPhases`] adds, then the restriction that comes with them.
    pub(super) fn added_phases(&mut self, effect: &Effect) -> Vec<String> {
        let &Effect::Turn(TurnEffect::AdditionalPhases {
            after,
            phases,
            only,
        }) = effect
        else {
            unreachable!("an instruction that adds phases");
        };
        let mut clauses = additional_phases(after, phases);
        // An ability that has said it is your main phase says "this phase".
        if after == TurnPhase::Main
            && let Some((&first, rest)) = phases.split_first()
            && self
                .ability
                .and_then(|ability| ability.condition().copied())
                == Some(YOUR_MAIN_PHASE)
        {
            let mut clause = format!(
                "there is an additional {} phase after this phase",
                name(first)
            );
            for &phase in rest {
                clause.push_str(" followed by an additional ");
                clause.push_str(name(phase));
                clause.push_str(" phase");
            }
            clauses = vec![clause];
        }
        clauses.extend(only.map(|rule| self.attackers_of_that_phase(rule)));
        clauses
    }

    /// "Only land creatures can attack during that combat phase": the restriction an added
    /// combat phase comes with, said of the creatures it leaves free to attack.
    fn attackers_of_that_phase(&mut self, rule: &crate::RuleChange) -> String {
        let kind = super::filters::Kind::Permanent;
        if let crate::Governed::Attack(Objects::All { filter, .. }) = rule.what {
            if let crate::Filter::All(
                [
                    creature @ crate::Filter::Types(crate::Types::CREATURE),
                    crate::Filter::Not(free),
                ],
            ) = filter
            {
                let free = self.noun(**free, kind).singular(kind);
                let creatures = self.noun(*creature, kind).plural(kind);
                return format!("only {free} {creatures} can attack during that combat phase");
            }
            let creatures = self.noun(filter, kind).plural(kind);
            return format!("{creatures} can't attack during that combat phase");
        }
        format!("{} during that phase", self.rule_change(rule))
    }

    /// "You control target player during that player's next turn", and "during their next turn"
    /// of a player the effect has named already.
    pub(super) fn control_player(
        &mut self,
        player: Players,
        span: crate::ControlSpan,
    ) -> Vec<String> {
        let named =
            matches!(player, Players::Target(n) if self.mentioned.get(n.index()) == Some(&true));
        let who = self.player(player);
        let when = match span {
            // "You gain control of target opponent during that player's next turn. After that
            // turn, that player takes an extra turn."
            crate::ControlSpan::NextTurnThenExtra => {
                return vec![format!(
                    "you gain control of {who} during that player's next turn. After that turn, \
                     that player takes an extra turn"
                )];
            }
            // "You control that player until Word of Command finishes resolving."
            crate::ControlSpan::ThisResolution => {
                let this = &self.this;
                return vec![format!("you control {who} until {this} finishes resolving")];
            }
            crate::ControlSpan::ThatSpellResolving => {
                return vec![format!(
                    "if the chosen card is cast as a spell, you control {} while that spell is \
                     resolving",
                    if named { "the player" } else { &who }
                )];
            }
            crate::ControlSpan::NextTurn if named || who == "target opponent" => "their next turn",
            crate::ControlSpan::NextTurn => "that player's next turn",
            crate::ControlSpan::NextCombatPhase => "their next combat phase",
            crate::ControlSpan::WhileSearching => "their library search",
        };
        vec![format!("you control {who} during {when}")]
    }
}

/// "If it's your main phase".
const YOUR_MAIN_PHASE: crate::Condition = crate::Condition::During {
    turn: Some(Players::You),
    point: crate::TurnPoint::Phase(TurnPhase::Main),
};

impl Ctx {
    /// "That player gets an additional combat step after this step", or for an end step, "there
    /// is an additional end step after this step". An ability that triggers only during your own
    /// turn's steps says "you get".
    pub(super) fn additional_step(&self, step: crate::TurnStep) -> Vec<String> {
        if step == crate::TurnStep::End {
            return vec!["there is an additional end step after this step".to_owned()];
        }
        let during_yours = matches!(
            self.ability.and_then(|ability| ability.condition()),
            Some(crate::Condition::During {
                turn: Some(crate::Players::You),
                ..
            })
        );
        let who = if during_yours {
            "you get"
        } else {
            "that player gets"
        };
        vec![format!(
            "{who} an additional {} after this step",
            super::words::step_noun(step),
        )]
    }
}

/// "After this main phase, there is an additional combat phase followed by an additional
/// main phase". A combat phase is "this phase".
pub(super) use super::added_phases::{additional_phases, after_second_main, emblem_text, name};

/// Whether a delayed ability's one instruction acts on the object it carries, which Oracle
/// text says before a step's trigger: "Return that card to the battlefield under its owner's
/// control at the beginning of the next end step."
fn names_carried(effect: &Effect) -> bool {
    matches!(
        effect.operands().objects,
        Some(Objects::Carried | Objects::CarriedYouControl | Objects::CarriedPart(_))
    )
}

/// Whether `trigger` is "whenever you attack this turn", a delayed trigger with a duration, which
/// carries what the effect that made it names and not the attackers.
pub(super) fn attacks_later(trigger: &crate::Trigger) -> bool {
    trigger.until.is_some() && matches!(trigger.event, TriggerEvent::PlayerAttacks(_))
}
