//! How the clauses of an effect are written and joined: a clause about a player
//! ("draw a card", "each opponent loses 2 life"), an instruction you carry out on objects
//! ("destroy target creature"), and two instructions joined by ", then".

use super::Ctx;
use super::conditions::controls::another_declined;
use super::joins::{
    continues_with_then, joined_by_then, push_joined, reorders, starts_sentence_with_then,
};
use super::named::after_subject;
use super::shared_subject::join_shared_subject;
use super::words::{colors, list};
use crate::Join;
use crate::PlayerDesignation::CitysBlessing;
use crate::effect::{Condition, Effect, Objects, Players, PutTo, Regeneration, Taken};
use crate::filter::Filter;
use crate::{Duration, Modification};
use conditionals::{exact_power_of_changed, power_within_colors, trails, trails_payment};

mod any_number;
mod before_return;
pub use any_number::render_any_number;
mod chosen;
mod conditionals;
mod delayed_tokens;
mod exchange;
mod exile;
mod exiled_from_hand;
mod for_each;
mod instead;
mod looks;
mod mastery;
mod moved;
mod named_x;
pub(super) mod pairs;
mod players;
mod plays;
mod plot_one;
mod riders;
mod shapes;
use shapes::greatest_power_of_all;
mod subject;
mod unless;

pub(super) use subject::subject_of;

impl Ctx {
    /// A conditional instruction, followed by its alternative when it has one.
    #[allow(clippy::too_many_lines, reason = "one arm per shape of condition")]
    pub(super) fn conditional(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Vec<String> {
        if let Some(clauses) = self.unpreventable_by_rider(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.spent_mana_said_last(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.checked_before_moving(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self
            .pay_or_else(condition, then, otherwise)
            .or_else(|| self.assimilate_or_else(condition, then, otherwise))
            .or_else(|| self.otherwise_may(condition, then, otherwise, previous))
        {
            return clauses;
        }
        if let Some(clauses) = self
            .two_conditions(condition, then, otherwise, previous)
            .or_else(|| self.unless_forms(condition, then, otherwise, previous))
        {
            return clauses;
        }
        // When the effect acts on the same target it checks, introduce the target first:
        // "Counter target spell if it's blue."
        if otherwise.is_none()
            && let Condition::Is(target @ Objects::Target(spec), Filter::ColorWords(color_words)) =
                condition
            && !self.target_is_plural(spec)
            && let Effect::Counter(affected)
            | Effect::Destroy {
                objects: affected,
                regeneration: Regeneration::Allowed,
            } = *then
            && affected == target
        {
            let color = list(&colors(color_words.read(&self.words)), "or");
            let mut clauses = self.effect(then);
            clauses[0].push_str(" if it's ");
            clauses[0].push_str(&color);
            return clauses;
        }
        if otherwise.is_none()
            && let Condition::Is(Objects::AttachedTo, filter) = condition
            && let Some(clauses) = self.may_pay_if_attached(filter, then)
        {
            return clauses;
        }
        if otherwise.is_none()
            && let Some(said) = super::shared_phrases::sacrificed_unless_spent(condition, then)
        {
            return vec![said];
        }
        if let Some(clauses) = self.return_as_creatures(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.draw_instead_if_blessed(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.adds_under(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_if_paid(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_from_graveyard(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_you_choose(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_of_same(condition, then, otherwise) {
            return clauses;
        }
        let cast_trigger = self.trigger.is_some_and(|trigger| trigger.event.is_cast());
        let did = matches!(condition, Condition::Did);
        let or_else = super::words::or_else(condition);
        // After a clause about another player, the outcome of a condition about a card says
        // who acts: "If a card with the chosen name was milled this way, you draw two cards."
        // "If they do, you create a Lander token": another player paid, so "you" is said.
        let state_you = self.other_subject && matches!(condition, Condition::HasChosenName(_))
            || did
                && matches!(previous, Some(Effect::Unless { player, .. }) if *player != Players::You);
        let state_you = state_you
            || another_declined(condition, previous)
            // "If the player can't, sacrifice this creature": its own sacrifice needs no "you".
            || self.could_not(condition, previous).is_some()
                && !matches!(then, Effect::Sacrifice(Objects::This));
        // An X threshold adds a second batch of tokens to the first.
        let additional_tokens = otherwise.is_none()
            && matches!(condition, Condition::Compare(crate::Amount::X, ..))
            && matches!(
                previous,
                Some(Effect::CreateTokens {
                    count: crate::Amount::X,
                    ..
                })
            )
            && matches!(
                then,
                Effect::CreateTokens {
                    count: crate::Amount::X,
                    ..
                }
            );
        // After another player's guess, "Otherwise, you draw a card".
        let state_you = state_you
            || matches!(
                previous,
                Some(Effect::Choice(
                    crate::ChoiceEffect::ChooseLandOrNonlandOpponentGuesses
                        | crate::ChoiceEffect::GuessChosenManaValue { .. }
                ))
            );
        let greatest = greatest_power_of_all(condition);
        let of_changed = (otherwise.is_none())
            .then(|| exact_power_of_changed(condition, then))
            .flatten();
        let within_colors = (otherwise.is_none())
            .then(|| power_within_colors(condition, then))
            .flatten()
            .map(|colors| format!("its power is less than or equal to {}", self.amount(colors)));
        let trailing = greatest
            || of_changed.is_some()
            || within_colors.is_some()
            || trails(condition, otherwise);
        let after_payment = otherwise.is_none() && trails_payment(condition, then);
        // "Create a 1/1 white Cat creature token. Then if you have the city's blessing, ...":
        // a check of the city's blessing after another instruction starts its own sentence
        // with "Then", because that instruction can be what gives the blessing.
        let total = Self::counter_total_after(condition, previous);
        let blessing = matches!(condition, Condition::Holds(_, CitysBlessing));
        // The same for the total power of creatures the instruction before may have raised.
        let power = matches!(
            condition,
            Condition::Compare(crate::Amount::Power(Objects::All { .. }), ..)
        );
        let say_then = total.is_some() || previous.is_some() && (blessing || power);
        // A condition about the object's own counters names it, so the instruction after says
        // "it": "If there are no mining counters on this land, sacrifice it."
        let names_this = matches!(
            condition,
            Condition::Compare(crate::Amount::Counters(Objects::This, _), ..)
        );
        let named_target = self.destroyed_target_in_graveyard(condition, previous);
        let destroyed = self.was_destroyed(condition, previous);
        let condition = match &named_target {
            _ if greatest => "no other creature has greater power".to_owned(),
            Some((_, name)) => format!("{name} is put into a graveyard this way"),
            None => of_changed
                .or(within_colors)
                .or(total)
                .unwrap_or_else(|| self.condition_after(condition, previous)),
        };
        let (condition, named_target) = match destroyed {
            Some((target, words)) => (words, Some((target, "its".to_owned()))),
            None => (
                condition,
                named_target.map(|(target, name)| (target, format!("{name}'s"))),
            ),
        };
        self.state_you |= state_you;
        let saved_it = self.this_is_it;
        self.this_is_it |= names_this;
        let saved_target = named_target.map(|target| self.named_condition_target.replace(target));
        let saved_do = std::mem::replace(&mut self.after_if_you_do, did);
        let mut clauses = self.effect(then);
        Self::those_also_gain(previous, then, &mut clauses);
        self.after_if_you_do = saved_do;
        if let Some(saved_target) = saved_target {
            self.named_condition_target = saved_target;
        }
        self.this_is_it = saved_it;
        if did
            && cast_trigger
            && let Effect::MayCast {
                player: Players::ThatPlayer,
                ..
            } = then
            && let Some(clause) = clauses.first_mut()
            && let Some(cast) = clause.strip_prefix("that player ")
        {
            *clause = format!("if the player does, they {cast}");
        } else if trailing && let [clause] = &mut clauses[..] {
            clause.push_str(" if ");
            clause.push_str(&condition);
        } else if after_payment && let Some(payment) = clauses.first_mut() {
            payment.push_str(" if ");
            payment.push_str(&condition);
        } else {
            let then = if say_then { "then " } else { "" };
            let also = if additional_tokens { "also " } else { "" };
            prefix(&mut clauses, &format!("{then}if {condition}, {also}"));
        }
        if let Some(otherwise) = otherwise {
            self.state_you = state_you;
            let mut more = self.effect(otherwise);
            prefix(&mut more, or_else);
            clauses.extend(more);
        }
        self.state_you = false;
        clauses
    }

    /// Each instruction's clauses in turn, with adjacent instructions joined where Oracle
    /// text puts them in one sentence.
    #[allow(clippy::too_many_lines)] // One chain of joins, then one loop over them.
    pub(super) fn sequence(&mut self, effects: &[Effect]) -> Vec<String> {
        // The casting line prints the entire awaken instruction, including its target.
        if let [
            ordinary @ ..,
            Effect::If {
                condition: Condition::Paid(crate::CastingKind::Awaken),
                otherwise: None,
                ..
            },
        ] = effects
        {
            return self.sequence(ordinary);
        }
        if let [Effect::Proliferate, Effect::Proliferate] = effects {
            let instruction = match self.next_join() {
                Some(Join::Then) => "proliferate, then proliferate again",
                _ => "proliferate twice",
            };
            return vec![instruction.to_owned()];
        }
        if let Some(clauses) = self
            .whole_shape(effects)
            .or_else(|| self.whole_passage(effects))
            .or_else(|| self.return_after_last_counter(effects))
            .or_else(|| self.optional_cost(effects))
            .or_else(|| self.exile_from_hand_or_battlefield(effects))
            .or_else(|| Self::choose_exiled_to_play(effects))
            .or_else(|| self.exile_until_then_bottom(effects))
            .or_else(|| self.counters_named_x(effects))
            .or_else(|| self.draw_for_control_given(effects))
            .or_else(|| Self::play_linked_top(effects))
            .or_else(|| self.exile_run(effects))
            .or_else(|| self.play_from_library_top(effects))
            .or_else(|| self.bury_then_damage(effects))
            .or_else(|| self.draw_and_reveal(effects))
            .or_else(|| super::revealed::chosen_to_hand(effects))
            .or_else(|| self.revealed_by_each(effects))
            .or_else(|| super::revealed::named_by_each(effects))
            .or_else(|| self.revealed_to_hand(effects))
            .or_else(|| self.revealed_and_sorted(effects))
            .or_else(|| self.revealed_until_then_bottomed(effects))
            .or_else(|| self.revealed_for_their_symbols(effects))
            .or_else(|| self.revealed_until_then_damage(effects))
            .or_else(|| self.may_instead_after_clash(effects))
            .or_else(|| self.revealed_then(effects))
            .or_else(|| self.look_and_take(effects))
            .or_else(|| self.plot_one_of_top(effects))
            .or_else(|| self.cast_exiled_then_hand(effects))
            .or_else(|| self.repeat_on_exiled(effects))
            .or_else(|| self.each_player_steps(effects))
            .or_else(|| self.chosen_for_each_player(effects))
            .or_else(|| self.reselected_together(effects))
            .or_else(|| self.chosen_and_acted_on(effects))
            .or_else(|| self.tap_others_and_lock_untap(effects))
            .or_else(|| self.fight_named_before(effects))
            .or_else(|| self.taken_by_attacker(effects))
            .or_else(|| self.if_you_did_not(effects))
            .or_else(|| self.any_number_tapped(effects))
            .or_else(|| self.any_number_sacrificed_then_sought(effects))
            .or_else(|| self.any_number_sacrificed_then_exiled(effects))
            .or_else(|| self.any_number_moved_then_counted(effects))
            .or_else(|| self.discard_any_number_then_investigate(effects))
            .or_else(|| self.reveal_from_hand_or_top(effects))
            .or_else(|| self.any_number_from_milled(effects))
            .or_else(|| self.one_of_each_from_milled(effects))
            .or_else(|| self.opponents_choice_returned(effects))
            .or_else(|| self.any_number_sacrificed_then_matched(effects))
            .or_else(|| self.any_number_exiled_then_reflexive(effects))
            .or_else(|| self.any_number_returned_attached(effects))
            .or_else(|| self.any_number_attached_and_put(effects))
            .or_else(|| self.copy_then_return_spell(effects))
            .or_else(|| self.copy_one_of_the_targets(effects))
            .or_else(|| self.draw_for_each_who_did_not_discard(effects))
            .or_else(|| self.said_together(effects))
            .or_else(|| self.two_tokens(effects))
        {
            return clauses;
        }
        if let Some(clause) = self
            .control_and_haste(effects)
            .or_else(|| self.token_hastes_and_attacks(effects))
            .or_else(|| self.token_attacks_this_combat(effects))
            .or_else(|| {
                self.records_and_or_nothing(0)
                    .then(|| self.tap_and_counters(effects))
                    .flatten()
            })
            .or_else(|| self.transform_and_attach(effects))
            .or_else(|| self.sacrificed_and_attached(effects))
            .or_else(|| {
                self.records_and_or_nothing(0)
                    .then(|| self.tap_and_freeze(effects))
                    .flatten()
            })
            .or_else(|| self.chosen_sacrifice(effects))
            .or_else(|| {
                self.records_and_or_nothing(0)
                    .then(|| self.self_counter_and_draw(effects))
                    .flatten()
            })
            .or_else(|| self.add_each_kind(effects))
            .or_else(|| self.change_and_replacement(effects))
        {
            return vec![clause];
        }
        if let Some(clauses) = self.add_kept_kinds(effects) {
            return clauses;
        }
        let mut clauses: Vec<String> = Vec::new();
        clauses.extend(self.choose_before_first(effects));
        let mut previous: Option<&Effect> = None;
        // The instruction whose outcome "those" still names: a change to those objects
        // leaves them the outcome.
        let mut made: Option<&Effect> = None;
        // Whether the sentence being written ends in a list that "and" has joined.
        let mut listed = false;
        let mut remaining = effects;
        while let [effect, rest @ ..] = remaining {
            // "~ deals 5 damage to target creature. Add {U}{R}{W}. ..."
            let mana = remaining
                .iter()
                .take_while(|effect| matches!(effect, Effect::AddManaOfKind { .. }))
                .count();
            if let Some(clause) = self.add_each_kind(&remaining[..mana]) {
                let (added, rest) = remaining.split_at(mana);
                clauses.push(clause);
                previous = added.last();
                made = previous;
                remaining = rest;
                continue;
            }
            if self.records_and_or_nothing(usize::from(previous.is_some()))
                && let Some((clause, count)) = self.join_player_instructions(previous, remaining)
            {
                // The joins it made, and the sentence break before them.
                self.joins_written += count - usize::from(previous.is_none());
                let (joined, rest) = remaining.split_at(count);
                clauses.push(clause);
                previous = joined.last();
                made = previous;
                remaining = rest;
                continue;
            }
            remaining = rest;
            if let [next, rest @ ..] = remaining
                && let Some(clause) = self.join_pair(previous, effect, next)
            {
                remaining = rest;
                let then = match previous.and_then(|_| self.next_join()) {
                    Some(join) => join == Join::Then,
                    None => previous.is_some_and(|before| joined_by_then(before, effect)),
                };
                let clause =
                    if previous.is_some_and(|before| starts_sentence_with_then(before, effect)) {
                        format!("then {clause}")
                    } else {
                        clause
                    };
                push_joined(&mut clauses, clause, then);
                // "... with a memory counter on it. Then for each creature card ..."
                // "... to your hand, then reorder your graveyard as you choose."
                let goes_on = |after: &&Effect| {
                    matches!(after, Effect::CreateCopies { .. })
                        || reorders(after)
                        || self.asks_whether_could(after, next)
                };
                previous = if exiled_from_hand::exiles_chosen_cards(effect, next) {
                    // "Target opponent exiles two cards from their hand and loses 2 life."
                    Some(effect)
                } else {
                    remaining.first().filter(goes_on).map(|_| next)
                };
                made = None;
                continue;
            }
            let join = previous.and_then(|_| self.next_join());
            let then = match join {
                Some(join) => join == Join::Then,
                None => previous.is_some_and(|before| continues_with_then(before, effect)),
            };
            let and = match join {
                Some(join) => matches!(join, Join::And | Join::AndShared),
                None => previous.is_some_and(|before| self.says_and(before, effect, rest)),
            };
            // "Draw three cards. Then discard two cards unless you discard a basic land
            // card": an instruction Oracle would join with ", then" starts a sentence of its
            // own with "Then" when an "unless" follows it.
            let then_unless = join.is_none() && previous.is_some_and(|before| {
                matches!(effect, Effect::Unless { effect: inner, .. } if joined_by_then(before, inner))
                    || matches!(
                        effect,
                        Effect::If {
                            condition,
                            then: inner,
                            otherwise: None,
                        } if unless::unless(*condition, inner).is_some()
                            && joined_by_then(before, inner)
                    )
            });
            let joined_gain = and && matches!(effect, Effect::AddPlayerCounters { .. });
            // "Create a token, then you gain 1 life": gaining life names you again.
            let goes_on = match join {
                // "... and you gain 2 life": gaining life names you again, and so does
                // every instruction of a card that names you.
                Some(_) => {
                    (then || and)
                        && !(self
                            .wording
                            .is_some_and(|w| w.names_you_at(self.joins_written)))
                        && !(subject_of(effect) == Some(Players::You)
                            && (self.names_you() || matches!(effect, Effect::GainLife { .. })))
                }
                None => (then && !matches!(effect, Effect::GainLife { .. })) || joined_gain,
            };
            self.continued = goes_on && previous.and_then(subject_of) == subject_of(effect);
            self.state_you |= and
                && subject_of(effect) == Some(Players::You)
                && previous
                    .and_then(subject_of)
                    .is_some_and(|s| s != Players::You);
            self.new_sentence(previous, effect, then || and);
            self.still_land_follows = super::combined::keeps_land(effect, rest.first());
            let mut more = self.sequence_step(previous, made, effect, clauses.is_empty());
            self.still_land_follows = false;
            self.continued = false;
            self.state_you = false;
            if then
                && let Some(last) = clauses.last_mut()
                && !more.is_empty()
            {
                let mut added = more.remove(0);
                if join.is_some() {
                    added = self.joined_it(added);
                }
                // "Surveil 2, then draw two cards": the first sentence goes on.
                if last.ends_with('.') {
                    last.pop();
                }
                last.push_str(", then ");
                last.push_str(&added);
                listed = false;
            } else if and
                && let Some(last) = clauses.last_mut()
                && !more.is_empty()
            {
                let added = more.remove(0);
                if join.is_some() {
                    let mut added = self.joined_it(added);
                    if join == Some(Join::AndShared)
                        && let Some(rest) = added.strip_prefix("put ")
                        && last.contains("put ")
                    {
                        added = rest.to_owned();
                    }
                    if join == Some(Join::AndShared)
                        && let Some(rest) = ["it", &self.this]
                            .iter()
                            .find_map(|subject| after_subject(&added, subject))
                        && ["can ", "can't ", "must "]
                            .iter()
                            .any(|verb| rest.starts_with(verb))
                    {
                        added = rest.to_owned();
                    }
                    self.push_and(last, &added, previous, effect, listed);
                } else {
                    last.push_str(" and ");
                    last.push_str(&added);
                }
                listed = join.is_some();
            } else {
                if join.is_none() {
                    join_shared_subject(&mut clauses, previous, effect, &mut more);
                }
                listed = false;
            }
            let starts_then = match join {
                Some(join) => join == Join::StopThen,
                None => {
                    then_unless
                        || previous.is_some_and(|before| starts_sentence_with_then(before, effect))
                }
            };
            if starts_then
                && let Some(first) = more.first_mut()
                && !first.starts_with("then ")
            {
                *first = format!("then {first}");
            }
            clauses.extend(more);
            previous = Some(effect);
            if !matches!(
                effect,
                Effect::Modify {
                    objects: Objects::Those,
                    ..
                }
            ) {
                made = previous;
            }
        }
        clauses
    }

    /// Render an instruction whose wording can depend on the preceding instruction, and on
    /// `made`, the instruction whose outcome "those" names.
    #[allow(clippy::too_many_lines)] // One match, an arm per pair of instructions.
    fn sequence_step(
        &mut self,
        previous: Option<&Effect>,
        made: Option<&Effect>,
        effect: &Effect,
        is_first_clause: bool,
    ) -> Vec<String> {
        if is_first_clause && let Some(clauses) = self.first_trigger_instruction(effect) {
            return clauses;
        }
        if let Some(clauses) = self.after_choice(previous, effect) {
            return clauses;
        }
        if let Some(clause) = self.drawn_for_destroyed(previous, effect) {
            return vec![clause];
        }
        if (self.milled_this_way || matches!(previous, Some(Effect::Mill { .. })))
            && let Some(clause) = self.put_each_milled(effect)
        {
            return vec![clause];
        }
        if let Some(clauses) = self.delayed_for_made_tokens(made, effect) {
            return clauses;
        }
        match (previous, effect) {
            // "Draw a card, then discard a card. When you discard a card this way, ...".
            (
                Some(Effect::Discard { .. }),
                &Effect::Reflexive {
                    condition: Some(Condition::Did),
                    ability,
                    carrying: None,
                    ..
                },
            ) if self.discarded == Some(false) => {
                self.reflexive_led("you discard a card this way", ability, false)
            }
            // "Target creature gets -2/-2 until end of turn. It gets an additional -1/-1 until
            // end of turn for each Desert you control."
            (
                Some(&Effect::Modify {
                    objects: before,
                    modifications: [Modification::ModifyPt(..)],
                    duration: Duration::EndOfTurn,
                }),
                &Effect::Modify {
                    objects,
                    modifications: [Modification::ModifyPtBy { .. }],
                    duration: Duration::EndOfTurn,
                },
            ) if before == objects => {
                let mut clauses = self.effect(effect);
                if let Some(first) = clauses.first_mut() {
                    *first = additional_until_end_of_turn(first);
                }
                clauses
            }
            // "Exile X target creatures. Return the exiled cards to the battlefield ...".
            (
                Some(Effect::Exile(exiled @ Objects::Target(_))),
                Effect::Delay {
                    ability,
                    object: Some(Objects::Those),
                    ..
                },
            ) if self.is_plural(*exiled) => {
                self.carried_exiled = true;
                let clauses = self.delay(*ability, None, None);
                self.carried_exiled = false;
                clauses
            }
            // "Exile up to one target creature card from a graveyard. If you exiled a card this
            // way, create ...": there may be no target, so Oracle says what "do" means.
            (
                Some(Effect::Exile(Objects::Target(n))),
                Effect::If {
                    condition: crate::Condition::Did,
                    then,
                    otherwise: None,
                },
                // "If you do, copy it. You may cast the copy." names the card itself.
            ) if !matches!(then, Effect::MayCast { copy: true, .. })
                && (self.targets.get(n.index())).is_some_and(|spec| {
                    spec.kind == crate::TargetKind::GraveyardCard && spec.optional
                }) =>
            {
                let mut clauses = self.effect(effect);
                if let Some(first) = clauses.first_mut() {
                    *first = first.replacen("if you do,", "if you exiled a card this way,", 1);
                }
                clauses
            }
            // "Exile Bahamut, then return it to the battlefield": a Saga that starts over says
            // nothing of whose control it returns under.
            (Some(Effect::Exile(Objects::This)), Effect::ReturnToBattlefield(Objects::Those)) => {
                vec!["return it to the battlefield".to_owned()]
            }
            // "You may look at and play those cards for as long as they remain exiled."
            (
                Some(Effect::Keyword(crate::KeywordEffect::ExileFaceDownSeenBy {
                    viewer,
                    cards: Objects::LibraryTop { count, .. },
                })),
                &Effect::PermitCast {
                    player,
                    cards: Objects::Those,
                    duration,
                    terms,
                },
            ) if *viewer == player => self.look_at_and_play(player, **count, duration, terms),
            // "When you put one or more Equipment onto the battlefield this way, ..."
            (
                Some(Effect::Dig {
                    take: Taken::Choose(choose),
                    ..
                }),
                Effect::Reflexive {
                    condition,
                    object: Some(Objects::Those),
                    ability,
                    ..
                },
            ) if matches!(choose.to, PutTo::Battlefield { .. }) => {
                let kind = super::filters::Kind::Permanent;
                // "When a creature is put onto the battlefield this way", of the one card a
                // look can put there.
                let lead = if let Some(Condition::Is(Objects::Those, _)) = condition {
                    let noun = self.noun(choose.filter, kind).indefinite(kind);
                    format!("{noun} is put onto the battlefield this way")
                } else {
                    let noun = self.noun(choose.filter, kind).plural(kind);
                    format!("you put one or more {noun} onto the battlefield this way")
                };
                self.reflexive_led(&lead, *ability, false)
            }
            (
                Some(Effect::CreateTokens { token, .. }),
                Effect::Reflexive {
                    condition: Some(Condition::Is(Objects::Those, Filter::Named(name))),
                    ability,
                    ..
                },
            ) if token.name == *name => self.reflexive(Some(Condition::Did), *ability),
            (
                Some(Effect::MayPayUpTo { .. } | Effect::MayPayAnyTimes { .. }),
                Effect::Reflexive {
                    condition: Some(Condition::Did),
                    ability,
                    ..
                },
            ) => self.reflexive_led("you pay this cost one or more times", *ability, false),
            (
                Some(Effect::DealDamage { .. }),
                Effect::If {
                    condition: Condition::Did,
                    then,
                    otherwise: None,
                },
            ) if let Some(clauses) = Ctx::dealt_damage_this_way(then) => clauses,
            (
                Some(before),
                Effect::If {
                    condition: Condition::Did,
                    then,
                    otherwise: None,
                },
            ) if Ctx::exchanges_life(before) => self.if_life_lost(then),
            (
                Some(before),
                Effect::If {
                    condition: Condition::Not(Condition::Did),
                    then,
                    otherwise: None,
                },
            ) if Ctx::creates_tokens(before) => self.unless_token_created(then),
            // A cast offered only under a condition may never have been offered, so "if you
            // don't" would be wrong: "If this spell was bargained, you may cast the exiled card
            // .... Put the exiled card into your hand if it wasn't cast this way."
            (
                Some(Effect::If {
                    then: Effect::MayCast { .. },
                    otherwise: None,
                    ..
                }),
                Effect::If {
                    condition: Condition::Not(Condition::Did),
                    then,
                    otherwise: None,
                },
            ) => {
                let mut clauses = self.effect(then);
                if let Some(last) = clauses.last_mut() {
                    last.push_str(" if it wasn't cast this way");
                }
                clauses
            }
            (
                _,
                Effect::If {
                    condition,
                    then,
                    otherwise,
                },
            ) => self.conditional(*condition, then, *otherwise, previous),
            // "Untap that creature." names the creature just taken or changed.
            (
                Some(Effect::Modify {
                    objects: Objects::Target(taken),
                    modifications: [change],
                    ..
                }),
                Effect::Untap(Objects::Target(untapped)),
            ) if taken == untapped && self.untaps_that_creature(*taken, change) => {
                vec!["untap that creature".to_owned()]
            }
            (
                Some(Effect::ShuffleTogether { players, .. }),
                Effect::ForEachPlayer {
                    players: draw_players,
                    starting_with_you: false,
                    effect:
                        Effect::Draw {
                            player: Players::ThatPlayer,
                            count: crate::Amount::ShuffledFor(Players::ThatPlayer),
                        },
                },
            ) if players == draw_players => {
                let draw = if *players == Players::You {
                    "draw"
                } else {
                    "draws"
                };
                vec![format!("{draw} that many cards")]
            }
            _ => self.effect_after(previous, effect),
        }
    }

    pub(super) fn shuffle_together(&mut self, players: Players, cards: Objects) -> Vec<String> {
        let clause = self.clause(players, ("shuffle", "shuffles"), |c| {
            let into = c.possessive(players);
            let what = match cards {
                Objects::And(
                    Objects::InZoneOf {
                        zone: crate::Zone::Hand,
                        filter: Filter::Any,
                        ..
                    },
                    Objects::All {
                        zone: crate::Zone::Battlefield,
                        filter: Filter::Any,
                    },
                ) => {
                    let own = if players == Players::You {
                        "you own"
                    } else {
                        "they own"
                    };
                    format!("all cards from {into} hand and all permanents {own}")
                }
                other => c.hand_graveyard_and(into.as_str(), other),
            };
            format!("{what} into {into} library")
        });
        vec![clause]
    }
}

/// Puts `words` before the first clause.
pub(super) fn prefix(clauses: &mut [String], words: &str) {
    if let Some(first) = clauses.first_mut() {
        *first = format!("{words}{}", super::words::uncapitalized(first));
    }
}

/// "It gets -1/-1 for each Desert you control until end of turn" as a second change of size:
/// "it gets an additional -1/-1 until end of turn for each Desert you control".
fn additional_until_end_of_turn(clause: &str) -> String {
    let clause = clause.replacen(" gets ", " gets an additional ", 1);
    match clause
        .strip_suffix(" until end of turn")
        .and_then(|rest| rest.split_once(" for each "))
    {
        Some((change, each)) => format!("{change} until end of turn for each {each}"),
        None => clause,
    }
}

/// An action said of another player: "discard a card" becomes "discards a card".
pub(super) fn third_person(action: &str) -> String {
    match action.split_once(' ') {
        Some((verb, rest)) => format!("{verb}s {rest}"),
        None => format!("{action}s"),
    }
}
