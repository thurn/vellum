//! Templates for instructions about turns and what happens later in them: a delayed
//! triggered ability, an extra turn, phase or step, an emblem, and control of a player's turn.

use super::Ctx;
use crate::ability::Behavior;
use crate::continuous::Duration;
use crate::definition::CardDef;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::index::AbilityIx;
use crate::trigger::{Subject, TriggerEvent};
use crate::{TurnPhase, Types};

impl Ctx {
    /// "For each -1/-1 counter you put on a creature this way, remove a -1/-1 counter from that
    /// creature at the beginning of the next end step": a delayed ability for each permanent.
    pub(super) fn per_counter_put(&self, index: u8) -> Vec<String> {
        let delayed = (self.face).and_then(|face| face.abilities.get(usize::from(index)));
        let text = delayed.and_then(|delayed| match delayed.body() {
            Behavior::Data(&Effect::RemoveCounters {
                objects: Objects::Carried,
                kind: Some(kind),
                count: Amount::Carried,
                up_to: false,
            }) => {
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
        // The spell chooses the object now. The delayed trigger can have separate
        // targets that are chosen only when the event happens.
        let target = if let Some(Objects::Target(spec)) = object
            && delayed.trigger().is_some_and(|t| {
                matches!(t.subject, crate::Subject::Carried(_)) || attacks_later(t)
            }) {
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
        let tokens = tokens.or(died.then_some(false)).or(target_plural);
        let saved = std::mem::replace(&mut self.carried_tokens_plural, tokens);
        let mut clauses = self.delayed(delayed);
        self.carried_tokens_plural = saved;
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
        let mut clauses = self.delay(ability, object, None);
        if let Some(player) = player {
            if object.is_none() {
                let who = self.player(player);
                if let Some(first) = clauses.first_mut() {
                    *first = first.replacen("that player", &who, 1);
                }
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

    /// A delayed triggered ability with a stated duration ([`Effect::GrantTrigger`]), its
    /// duration first: "until your next turn, whenever a creature attacks you or a
    /// planeswalker you control, it gets -1/-0 until end of turn" (CR 603.7b).
    ///
    /// One about a `player` chooses them first: "choose target opponent. Whenever a creature you
    /// control deals combat damage to that player this turn, ...".
    pub(super) fn grant_trigger(
        &mut self,
        ability: AbilityIx,
        player: Option<Players>,
    ) -> Vec<String> {
        if let Some(player) = player
            && let Some(clauses) = self.grant_until_their_next_turn(ability, player)
        {
            return clauses;
        }
        let mut clauses = self.granted_trigger(ability);
        if let Some(player) = player
            && self.waits_for_a_cast(ability)
            && let Some(first) = clauses.first_mut()
        {
            // "When each opponent next casts a spell": an ability for each of them.
            let each = matches!(player, Players::EachOpponent | Players::EachPlayer);
            let who = if each {
                self.player(player)
            } else {
                "that player".to_owned()
            };
            *first = first.replacen(
                "whenever that player casts ",
                &format!("when {who} next casts "),
                1,
            );
            if each {
                return clauses;
            }
        }
        // "Choose an opponent. At the beginning of that player's next end step, ...": the
        // instruction before chose them.
        if let Some(player) = player.filter(|&player| player != Players::Chosen) {
            clauses.insert(0, format!("choose {}", self.player(player)));
        }
        clauses
    }

    /// Whether the face's `ability` waits for the next spell that a player casts.
    fn waits_for_a_cast(&self, ability: AbilityIx) -> bool {
        (self.face)
            .and_then(|face| face.abilities.get(ability.index())?.trigger())
            .is_some_and(|t| t.event == TriggerEvent::Casts && t.until.is_none())
    }

    /// [`Ctx::grant_trigger`] without the player it is about.
    #[expect(clippy::too_many_lines, reason = "one arm per duration lead")]
    fn granted_trigger(&mut self, ability: AbilityIx) -> Vec<String> {
        let granted = self
            .face
            .and_then(|face| face.abilities.get(ability.index()));
        let Some(granted) = granted else {
            return vec!["[delayed ability]".to_owned()];
        };
        let mut clauses = self.delayed(granted);
        let Some(trigger) = granted.trigger() else {
            return clauses;
        };
        // A permanent's ability that makes one for the turn says so first: "Until end of turn,
        // whenever you cast a black spell, put a +1/+1 counter on this creature."
        let from_a_permanent =
            (self.ability).is_some_and(|ability| ability.kind() != crate::AbilityKind::Spell);
        let from_activated =
            (self.ability).is_some_and(|ability| ability.kind() == crate::AbilityKind::Activated);
        let batch_to_that_player = from_activated && is_batch_to_that_player(trigger, granted);
        if from_a_permanent
            && trigger.until == Some(Duration::EndOfTurn)
            && (matches!(trigger.event, TriggerEvent::Dies) || batch_to_that_player)
            && let Some(first) = clauses.first_mut()
        {
            prepend_until_end_of_turn(first, batch_to_that_player);
            return clauses;
        }
        let lead = match (trigger.until, trigger.event) {
            // These events already include "this turn".
            (
                Some(Duration::EndOfTurn),
                TriggerEvent::CombatDamageBatch
                | TriggerEvent::Attacks
                | TriggerEvent::Step(_)
                | TriggerEvent::GainsLife
                | TriggerEvent::GainsLifeFromSpell(_)
                | TriggerEvent::PutIntoGraveyard { .. }
                | TriggerEvent::PutIntoGraveyardFrom(_)
                | TriggerEvent::Enters
                | TriggerEvent::Leaves
                | TriggerEvent::Casts
                | TriggerEvent::CastsFrom(_)
                | TriggerEvent::CastUsingTeamwork
                | TriggerEvent::CastsOrCopies
                | TriggerEvent::Copies
                | TriggerEvent::PlayerAttacks(_)
                | TriggerEvent::DealsDamage { .. },
            )
            // And these "this combat".
            | (
                Some(Duration::EndOfCombat),
                TriggerEvent::AttacksAndIsntBlocked | TriggerEvent::BlocksOrBecomesBlocked { .. },
            )
            | (Some(Duration::Indefinite) | None, _) => return clauses,
            (Some(Duration::EndOfTurn), _) => "until end of turn".to_owned(),
            (Some(Duration::UntilYourNextTurn), _) => "until your next turn".to_owned(),
            (Some(Duration::UntilYourNextEndStep), _) => "until your next end step".to_owned(),
            (Some(Duration::UntilYourNextUpkeep), _) => "until your next upkeep".to_owned(),
            (Some(Duration::EndOfNextTurn), _) => "this turn and next turn".to_owned(),
            (Some(Duration::UntilTheirNextUntapStep(_)), _) => {
                "until its controller's next untap step".to_owned()
            }
            (Some(Duration::UntilNextEndStep), _) => "until the next end step".to_owned(),
            (Some(Duration::EndOfYourNextTurn), _) => "until the end of your next turn".to_owned(),
            (Some(Duration::EndOfTheirNextTurn), _) => {
                "until the end of their next turn".to_owned()
            }
            (Some(Duration::UntilTheirNextEndStep), _) => {
                "until that player's next end step".to_owned()
            }
            (Some(Duration::UntilTheirNextTurn(_)), _) => {
                "until that player's next turn".to_owned()
            }
            (Some(Duration::DuringTheirNextTurn), _) => "during that player's next turn".to_owned(),
            (Some(Duration::WhileControlled), _) => {
                "until you lose control of the spell or the permanent it becomes".to_owned()
            }
            (Some(Duration::WhileAttached), _) => "until it becomes unattached".to_owned(),
            (Some(Duration::ControllersNextCombat), _) => {
                "during its controller's next combat phase".to_owned()
            }
            (Some(Duration::EndOfCombat), _) => "until end of combat".to_owned(),
            (Some(Duration::ThatCombat), _) => "that combat".to_owned(),
            (Some(Duration::UntilTurnedFaceDown), _) => {
                format!("until {} is turned face down", self.this)
            }
            (Some(Duration::UntilAnotherExiledWithThis), _) => {
                format!("until you exile another card with {}", self.this)
            }
            (Some(Duration::UntilThisCardCastFromExile), _) => {
                format!("until {} is cast from exile", self.this)
            }
            (Some(Duration::WhileAffectedHas(kind)), _) => super::words::while_it_has(kind, "it"),
            (Some(Duration::WhileAffectedMatches(filter)), _) => {
                super::while_it_has::while_it_is(filter, "it")
            }
            (Some(lasts @ (Duration::WhileAffectedTapped | Duration::WhileMonarch(_))), _) => {
                super::words::duration_suffix(lasts, &self.this)[1..].to_owned()
            }
            (Some(Duration::WhileAnyCarriedExiled), _) => {
                "for as long as any of those cards remain exiled".to_owned()
            }
            (Some(Duration::WhilePlayerHas(kind)), _) => {
                format!(
                    "for as long as they have {} counter",
                    super::words::with_article(kind.name())
                )
            }
            (Some(Duration::WhileAttachedToIt(attachment)), _) => {
                super::while_attached::kept_by(*attachment, &self.this)
            }
            (Some(Duration::WhileSource(bound)), _) => {
                super::words::source_bound(bound, &self.this)
            }
        };
        match clauses.first_mut() {
            Some(first) => *first = format!("{lead}, {}", super::words::uncapitalized(first)),
            None => clauses.push(lead),
        }
        clauses
    }

    /// A reflexive triggered ability made in the middle of an effect ([`Effect::Reflexive`]):
    /// "when a creature card is exiled this way, put a +1/+1 counter on target creature you
    /// control" (CR 603.12). The condition is about what the instruction before did, so it is
    /// written before the text turns to the reflexive ability's own targets.
    pub(super) fn reflexive(
        &mut self,
        condition: Option<Condition>,
        ability: AbilityIx,
    ) -> Vec<String> {
        self.reflexive_after(condition, ability, false)
    }

    /// [`Ctx::reflexive`], where `named` says the sentence before named the source, so the
    /// reflexive ability calls it "it", as exert's "When you do, it deals 4 damage".
    pub(super) fn reflexive_after(
        &mut self,
        condition: Option<Condition>,
        ability: AbilityIx,
        named: bool,
    ) -> Vec<String> {
        let lead = match condition {
            Some(condition) => self.reflexive_condition(condition),
            None => "you do".to_owned(),
        };
        self.reflexive_led(&lead, ability, named)
    }

    /// [`Ctx::reflexive_after`] whose condition is already worded as `lead`.
    pub(super) fn reflexive_led(
        &mut self,
        lead: &str,
        ability: AbilityIx,
        named: bool,
    ) -> Vec<String> {
        let reflexive = self
            .face
            .and_then(|face| face.abilities.get(ability.index()));
        let Some(reflexive) = reflexive else {
            return vec![format!("when {lead}, [reflexive ability]")];
        };
        let saved = (
            self.targets,
            std::mem::take(&mut self.mentioned),
            self.trigger,
            self.subject,
            self.group,
        );
        self.begin(reflexive.targets(), reflexive.trigger());
        let lead = self.trigger_condition(format!("when {lead}"), reflexive);
        if let Some(modal) = reflexive.modes() {
            let paragraph = self.modal_after(&lead, reflexive, modal);
            (
                self.targets,
                self.mentioned,
                self.trigger,
                self.subject,
                self.group,
            ) = saved;
            return vec![super::words::uncapitalized(&paragraph)];
        }
        let source_was_named = named
            || matches!(
                reflexive.condition(),
                Some(Condition::Compare(Amount::Count(Objects::Other(_)), _, _))
            );
        let next_defender = self.reflexive_defending_player
            || saved.2.is_some_and(|trigger| {
                trigger.records_defending_player() && trigger.whose == Players::EachPlayer
            });
        let saved_defender = std::mem::replace(&mut self.reflexive_defending_player, next_defender);
        let saved_this = std::mem::replace(&mut self.this_is_it, source_was_named);
        let mut clauses = self.body(reflexive.body());
        self.this_is_it = saved_this;
        self.reflexive_defending_player = saved_defender;
        (
            self.targets,
            self.mentioned,
            self.trigger,
            self.subject,
            self.group,
        ) = saved;
        match clauses.first_mut() {
            Some(first) => *first = format!("{lead}, {}", super::words::uncapitalized(first)),
            None => clauses.push(lead),
        }
        clauses
    }

    /// The condition of a reflexive ability: "a creature card is exiled this way" of what the
    /// instruction before moved, "you discard one or more nonland cards this way" of what it
    /// discarded, and otherwise the condition as it follows "if".
    fn reflexive_condition(&mut self, condition: Condition) -> String {
        let kind = super::filters::Kind::Card(None);
        if let (Condition::Is(Objects::Those, filter), Some(done)) = (condition, self.done_this_way)
        {
            let noun = self.noun(filter, kind).indefinite(kind);
            return format!("{noun} is {done} this way");
        }
        if let Condition::Compare(
            Amount::Count(Objects::Matching(Objects::Those, filter)),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
            && self.discarded.is_some()
        {
            // One card discarded is "a nonland card", and several are "one or more".
            if self.discarded == Some(false) {
                let noun = self.noun(*filter, kind).indefinite(kind);
                return format!("you discard {noun} this way");
            }
            let noun = self.noun(*filter, kind).plural(kind);
            return format!("you discard one or more {noun} this way");
        }
        // "When you discard a card this way", of the one card just discarded.
        if let Condition::Compare(
            Amount::Count(Objects::Those),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ) = condition
            && self.discarded == Some(false)
        {
            return "you discard a card this way".to_owned();
        }
        self.condition(condition)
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
                            && trigger.event == TriggerEvent::Leaves)
                    // "Draw a card at the beginning of the next turn's upkeep."
                    || trigger.next_turn && matches!(effect, Effect::Draw { .. })
                    || self.wording.is_some_and(|wording| wording.puts_time_last()) =>
            {
                let mut clauses = self.body(ability.body());
                let lead = self.trigger_text(trigger);
                if let Some(last) = clauses.last_mut() {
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
                    effect.any(&|instruction| {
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
    /// ([`Effect::AdditionalStepPhases`]).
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

    /// The phases an [`Effect::AdditionalPhases`] adds, then the restriction that comes with them.
    pub(super) fn added_phases(&mut self, effect: &Effect) -> Vec<String> {
        let &Effect::AdditionalPhases {
            after,
            phases,
            only,
        } = effect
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

/// "That player gets an additional combat step after this step", or for an end step, "there is
/// an additional end step after this step".
pub(super) fn additional_step(step: crate::TurnStep) -> Vec<String> {
    if step == crate::TurnStep::End {
        return vec!["there is an additional end step after this step".to_owned()];
    }
    vec![format!(
        "that player gets an additional {} after this step",
        super::words::step_noun(step),
    )]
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

fn is_batch_to_that_player(trigger: &crate::Trigger, granted: &crate::Ability) -> bool {
    if trigger.event != TriggerEvent::CombatDamageBatch {
        return false;
    }
    let mut named = false;
    granted.walk(&mut |node| {
        named |= matches!(node, crate::Node::Players(Players::ThatPlayer));
    });
    named
}

fn prepend_until_end_of_turn(first: &mut String, batch_to_that_player: bool) {
    let mut said = first.replacen(" this turn", "", 1);
    if batch_to_that_player {
        said = said.replacen("to one or more players", "to a player", 1);
    }
    *first = format!("until end of turn, {}", super::words::uncapitalized(&said));
}

#[cfg(test)]
mod tests {
    use crate::continuous::{Duration, Modification};
    use crate::definition::{Face, card};
    use crate::effect::build::{grant_trigger, modify, that_card};
    use crate::trigger::{Subject, Trigger, TriggerEvent};
    use crate::{Ability, CardDef, Types};

    /// A delayed ability with a stated duration says its duration first, and calls the
    /// attacker it is about "it": Tamiyo, Seasoned Scholar's "+2: Until your next turn, whenever
    /// a creature attacks you or a planeswalker you control, it gets -1/-0 until end of turn."
    #[test]
    fn a_delayed_ability_with_a_duration_says_it_first() {
        static WATCH: CardDef = card(
            "Watch",
            &[Face::EMPTY.types(Types::SORCERY).abilities(&[
                Ability::spell().effect(&grant_trigger(1)),
                Ability::triggered(
                    &Trigger::of(
                        TriggerEvent::Attacks,
                        Subject::AttackingYouOrYourPlaneswalkers,
                    )
                    .until(Duration::UntilYourNextTurn),
                )
                .effect(&modify(
                    that_card(),
                    &[Modification::ModifyPt(-1, 0)],
                    Duration::EndOfTurn,
                )),
            ])],
        );
        assert_eq!(
            super::super::render(&WATCH),
            "Until your next turn, whenever a creature attacks you or a planeswalker you \
             control, it gets -1/-0 until end of turn."
        );
    }
}
