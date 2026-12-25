//! How the clauses of an effect are written and joined: a clause about a player
//! ("draw a card", "each opponent loses 2 life"), an instruction you carry out on objects
//! ("destroy target creature"), and two instructions joined by ", then".

use super::Ctx;
use super::conditions::controls::another_declined;
use super::joins::{continues_with_then, joined_by_then, push_joined, starts_sentence_with_then};
use super::shared_subject::join_shared_subject;
use super::words::{colors, list};
use crate::Join;
use crate::PlayerDesignation::CitysBlessing;
use crate::effect::{
    Amount, Comparison, Condition, Effect, Objects, Players, PutTo, Regeneration, Span, Taken,
    Tally,
};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::trigger::TriggerEvent;
use crate::{Duration, Modification, Stat};

mod any_number;
pub use any_number::render_any_number;
mod chosen;
mod delayed_tokens;
mod exchange;
mod exile;
mod instead;
mod looks;
mod moved;
mod named_x;
mod pairs;
mod plays;
mod plot_one;
mod riders;
mod shapes;
mod subject;
mod unless;

pub(super) use subject::subject_of;

impl Ctx {
    /// A clause about `player`: "draw a card" for you, "you may draw a card" after a "may",
    /// "each opponent loses 2 life" for another player. Within `rest`, a player's things are
    /// "your" or "their" things when they are the subject's.
    pub(super) fn clause(
        &mut self,
        player: Players,
        (base, third): (&str, &str),
        rest: impl FnOnce(&mut Ctx) -> String,
    ) -> String {
        let may = std::mem::take(&mut self.may);
        let continued = std::mem::take(&mut self.continued);
        let state_you = std::mem::take(&mut self.state_you);
        let subject = (player != Players::You).then(|| self.player(player));
        self.other_subject |= subject.is_some();
        let saved = self.subject.replace(player);
        let rest = rest(self);
        self.subject = saved;
        let rest = if rest.is_empty() {
            rest
        } else {
            format!(" {rest}")
        };
        // "They" of a gift (see CR 702.174d) takes the plural verb: "they draw a card".
        let third = if player == Players::GiftRecipient {
            base
        } else {
            third
        };
        match (subject, may) {
            (Some(_), false) if continued => format!("{third}{rest}"),
            (None, false) if (state_you || self.names_you()) && !continued => {
                format!("you {base}{rest}")
            }
            (None, false) => format!("{base}{rest}"),
            (None, true) => format!("you may {base}{rest}"),
            (Some(who), false) => format!("{who} {third}{rest}"),
            (Some(who), true) => format!("{who} may {base}{rest}"),
        }
    }

    /// A clause that says "you" where another would say nothing: "you gain 2 life", "you
    /// win the game", as Oracle text words these.
    pub(super) fn stated(
        &mut self,
        player: Players,
        verb: (&str, &str),
        rest: impl FnOnce(&mut Ctx) -> String,
    ) -> String {
        let plain = player == Players::You
            && !self.may
            && !self.continued
            && !self.state_you
            && !self.names_you();
        let clause = self.clause(player, verb, rest);
        if plain {
            format!("you {clause}")
        } else {
            clause
        }
    }

    /// "Each player shuffles ...": the players as the subject of each clause about one of
    /// them, or "for each opponent, ..." when the clauses are about someone else.
    pub(super) fn for_each_player(&mut self, players: Players, effect: &Effect) -> Vec<String> {
        // "Each player returns to the battlefield all cards they own exiled with it" (Parallax
        // Wave, Parallax Tide): each player's own cards among those exiled with this permanent
        // return, as the card says it, rather than as one group "under their owners' control".
        if players == Players::EachPlayer
            && let Effect::ReturnToBattlefield(Objects::Matching(
                Objects::ExiledWithThis,
                Filter::Owned(Players::You),
            )) = effect
        {
            return vec![
                "each player returns to the battlefield all cards they own exiled with it"
                    .to_owned(),
            ];
        }
        if subject_of(effect) == Some(Players::ThatPlayer) {
            let saved = self.group.replace(players);
            let clauses = self.effect(effect);
            self.group = saved;
            return clauses;
        }
        let each = match players {
            Players::EachOpponent => "opponent".to_owned(),
            Players::EachPlayer => "player".to_owned(),
            // "For each opponent who can't", not "for each each opponent who can't".
            Players::Unable => self.player(players).replacen("each ", "", 1),
            other @ (Players::You
            | Players::Target(_)
            | Players::ControllerOf(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::DefendingPlayer
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::ThatPlayer
            | Players::SubgameNonwinners
            | Players::Unpaid
            | Players::DealtCombatDamageByThisThisTurn
            | Players::OpponentsWhoAttackedYou
            | Players::EachOther(_)) => self.player(other),
        };
        let mut clauses = self.effect(effect);
        // "For each opponent who can't, you draw a card", where "you" is not the one spoken of.
        if players == Players::Unable && subject_of(effect) == Some(Players::You) {
            prefix(&mut clauses, "you ");
        }
        prefix(&mut clauses, &format!("for each {each}, "));
        clauses
    }

    /// "For each of those cards, [effect]", where the effect names the card it is being done
    /// for as "the card" ([`Objects::Each`]). An effect unless you pay a cost is said as the
    /// choice it is, the cost first and then the effect, which CR 118.12a says means the same.
    pub(super) fn for_each_object(&mut self, objects: Objects, effect: &Effect) -> Vec<String> {
        // One card exiled by the instruction before is named as such, with no "for each".
        if objects == Objects::Those && self.exiled_one {
            let saved = self.each.replace(super::EachObject {
                yours: self.those_yours,
                reference: super::EXILED_CARD,
            });
            let clauses = self.effect(effect);
            self.each = saved;
            return clauses;
        }
        let (each, reference) = if let Objects::All { zone, filter } = objects {
            (self.every_object(zone, filter, false), "it")
        } else if objects == Objects::Those {
            ("of those cards".to_owned(), "the card")
        } else {
            (format!("of {}", self.objects(objects)), "the card")
        };
        let saved = self.each.replace(super::EachObject {
            yours: objects == Objects::Those && self.those_yours,
            reference,
        });
        let mut clauses = if let Effect::Unless {
            effect,
            player: Players::You,
            cost,
        } = *effect
        {
            let pay = self.unless(Players::You, "you", cost);
            let pay = pay.strip_prefix("you ").unwrap_or(&pay).to_owned();
            let mut clauses = self.effect(effect);
            prefix(&mut clauses, &format!("{pay} or "));
            clauses
        } else if let Some(clause) = Self::owner_may_play(objects, effect) {
            vec![clause]
        } else {
            self.effect(effect)
        };
        self.each = saved;
        prefix(&mut clauses, &format!("for each {each}, "));
        clauses
    }

    /// "Draw two cards", or "draw two additional cards" in an ability that triggers at the
    /// beginning of a draw step, beside the draw the turn-based action makes.
    pub(super) fn draw(&mut self, player: Players, count: Amount) -> String {
        if count == Amount::ThatMany
            && let Some(from) = self.counted_exile.take()
        {
            return Self::draw_for_exiled(from);
        }
        let additional = self
            .trigger
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Step(TurnStep::Draw)));
        // "Whenever an opponent draws their second card each turn, you draw two cards." After
        // "if you do", which has said who acts, it is "draw a card" again (Mind's Eye).
        self.state_you |= !self.after_if_you_do
            && self.trigger.is_some_and(|trigger| {
                matches!(trigger.event, TriggerEvent::Draws(_))
                    && trigger.whose == Players::EachOpponent
                    // "If one or more of them entered from exile ..., you draw a card."
                    || matches!(trigger.event, TriggerEvent::EntersFromOrCastFrom(_))
            });
        self.state_you |= self.opponent_attacks();
        if !additional {
            return self.cards(player, ("draw", "draws"), count);
        }
        self.discarded = None;
        self.those_named = None;
        let clause = self.clause(player, ("draw", "draws"), |c| {
            if matches!(count, Amount::Fixed(1)) {
                "an additional card".to_owned()
            } else {
                c.count_of(count, "additional card", "additional cards")
            }
        });
        self.plural = !matches!(count, Amount::Fixed(1));
        clause
    }

    /// "Return target creature to its owner's hand. If it was tapped, create a Map token.": the
    /// creature is asked about while it is still on the battlefield, so both branches return it.
    pub(super) fn tapped_before_return(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Is(target @ Objects::Target(_), Filter::Tapped) = condition else {
            return None;
        };
        let &Effect::Sequence([first @ Effect::ReturnToHand(moved), rest]) = then else {
            return None;
        };
        let Some(&Effect::ReturnToHand(also)) = otherwise else {
            return None;
        };
        if *moved != target || also != target {
            return None;
        }
        let mut clauses = self.effect(first);
        clauses.push(format!("if it was tapped, {}", self.effect(rest).join(" ")));
        Some(clauses)
    }

    /// A conditional instruction, followed by its alternative when it has one.
    pub(super) fn conditional(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
        previous: Option<&Effect>,
    ) -> Vec<String> {
        if let Some(clauses) = self.unless_forms(condition, then, otherwise, previous) {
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
        if let Some(clauses) = self.draw_instead_if_blessed(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_if_paid(condition, then, otherwise) {
            return clauses;
        }
        if let Some(clauses) = self.instead_from_graveyard(condition, then, otherwise) {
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
        let state_you = state_you || another_declined(condition, previous);
        let greatest = greatest_power_of_all(condition);
        let trailing = greatest || trails(condition, otherwise);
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
        let condition = match &named_target {
            _ if greatest => "no other creature has greater power".to_owned(),
            Some((_, name)) => format!("{name} is put into a graveyard this way"),
            None => total.unwrap_or_else(|| self.condition_after(condition, previous)),
        };
        self.state_you |= state_you;
        let saved_it = self.this_is_it;
        self.this_is_it |= names_this;
        let saved_target = named_target.map(|target| self.named_condition_target.replace(target));
        let saved_do = std::mem::replace(&mut self.after_if_you_do, did);
        let mut clauses = self.effect(then);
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
        } else {
            let then = if say_then { "then " } else { "" };
            prefix(&mut clauses, &format!("{then}if {condition}, "));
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
        if let Some(clauses) = self
            .whole_shape(effects)
            .or_else(|| self.optional_cost(effects))
            .or_else(|| Self::choose_exiled_to_play(effects))
            .or_else(|| self.exile_until_then_bottom(effects))
            .or_else(|| self.counters_named_x(effects))
            .or_else(|| self.draw_for_control_given(effects))
            .or_else(|| self.exile_run(effects))
            .or_else(|| self.play_from_library_top(effects))
            .or_else(|| self.revealed_by_each(effects))
            .or_else(|| self.revealed_to_hand(effects))
            .or_else(|| self.may_instead_after_clash(effects))
            .or_else(|| self.revealed_then(effects))
            .or_else(|| self.look_and_take(effects))
            .or_else(|| self.plot_one_of_top(effects))
            .or_else(|| self.cast_exiled_then_hand(effects))
            .or_else(|| self.repeat_on_exiled(effects))
            .or_else(|| self.each_player_steps(effects))
            .or_else(|| self.chosen_for_each_player(effects))
            .or_else(|| self.chosen_and_acted_on(effects))
            .or_else(|| self.tap_others_and_lock_untap(effects))
            .or_else(|| self.fight_named_before(effects))
            .or_else(|| self.taken_by_attacker(effects))
            .or_else(|| self.if_you_did_not(effects))
            .or_else(|| self.any_number_tapped(effects))
            .or_else(|| self.any_number_sacrificed_then_sought(effects))
            .or_else(|| self.any_number_sacrificed_then_exiled(effects))
            .or_else(|| self.discard_any_number_then_investigate(effects))
            .or_else(|| self.reveal_from_hand_or_top(effects))
            .or_else(|| self.any_number_from_milled(effects))
            .or_else(|| self.draw_for_each_who_did_not_discard(effects))
            .or_else(|| self.return_then_if_another(effects))
        {
            return clauses;
        }
        if let Some(clause) = self
            .control_and_haste(effects)
            .or_else(|| self.token_hastes_and_attacks(effects))
            .or_else(|| self.token_attacks_this_combat(effects))
            .or_else(|| self.tap_and_counters(effects))
            .or_else(|| self.transform_and_attach(effects))
            .or_else(|| self.tap_and_freeze(effects))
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
                push_joined(&mut clauses, clause, then);
                previous = None;
                made = None;
                continue;
            }
            let join = previous.and_then(|_| self.next_join());
            let then = match join {
                Some(join) => join == Join::Then,
                None => previous.is_some_and(|before| continues_with_then(before, effect)),
            };
            let and = match join {
                Some(join) => join == Join::And,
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
                        && !(subject_of(effect) == Some(Players::You)
                            && (self.names_you() || matches!(effect, Effect::GainLife { .. })))
                }
                None => (then && !matches!(effect, Effect::GainLife { .. })) || joined_gain,
            };
            self.continued = goes_on && previous.and_then(subject_of) == subject_of(effect);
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
                last.push_str(", then ");
                last.push_str(&added);
                listed = false;
            } else if and
                && let Some(last) = clauses.last_mut()
                && !more.is_empty()
            {
                let added = more.remove(0);
                if join.is_some() {
                    let added = self.joined_it(added);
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
                    otherwise: None,
                    ..
                },
            ) if (self.targets.get(n.index())).is_some_and(|spec| {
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
                Some(Effect::Keyword(crate::KeywordEffect::ExileFaceDownSeenBy { viewer, .. })),
                &Effect::PermitCast {
                    player,
                    cards: Objects::Those,
                    duration,
                    terms,
                },
            ) if *viewer == player => self.look_at_and_play(player, duration, terms),
            // "When you put one or more Equipment onto the battlefield this way, ..."
            (
                Some(Effect::Dig {
                    take: Taken::Choose(choose),
                    ..
                }),
                Effect::Reflexive {
                    object: Some(Objects::Those),
                    ability,
                    ..
                },
            ) if matches!(choose.to, PutTo::Battlefield { .. }) => {
                let kind = super::filters::Kind::Permanent;
                let noun = self.noun(choose.filter, kind).plural(kind);
                let lead = format!("you put one or more {noun} onto the battlefield this way");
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
            _ => self.effect_after(previous, effect),
        }
    }

    /// The verb for the clause being written: `base` for you or after "may", `third`
    /// otherwise.
    pub(super) fn verb<'a>(&self, base: &'a str, third: &'a str) -> &'a str {
        match self.subject {
            // "They" of a gift (see CR 702.174d) takes the plural verb: "they draw a card".
            Some(Players::You | Players::GiftRecipient) | None => base,
            Some(_) => third,
        }
    }

    /// "Destroy target creature", an instruction you carry out on objects, with `rest` after
    /// them. What it acted on is what "it" or "them" means next.
    pub(super) fn acts(&mut self, verb: (&str, &str), objects: Objects, rest: &str) -> String {
        // What this instruction acts on is what "those" means next, not a discarded card.
        self.discarded = None;
        self.those_named = None;
        let lead = self.per_lead(objects);
        // One for each player is said of one at a time: "into its owner's library".
        let every_other = matches!(objects, Objects::Other(Objects::All { .. }));
        let plural = lead.is_empty() && (every_other || self.is_plural(objects));
        let clause = self.clause(Players::You, verb, |c| {
            format!("{}{rest}", c.moved(objects))
        });
        self.plural = plural;
        format!("{lead}{clause}")
    }

    /// "Draw two cards", "target player mills two cards".
    pub(super) fn cards(&mut self, player: Players, verb: (&str, &str), count: Amount) -> String {
        self.discarded = None;
        self.those_named = None;
        let clause = self.clause(player, verb, |c| {
            // "Draw a card for each creature that died this turn."
            if count == Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn) {
                "a card for each creature that died this turn".to_owned()
            } else {
                c.count_of(count, "card", "cards")
            }
        });
        self.plural = !matches!(count, Amount::Fixed(1));
        clause
    }
}

/// Puts `words` before the first clause.
pub(super) fn prefix(clauses: &mut [String], words: &str) {
    if let Some(first) = clauses.first_mut() {
        *first = format!("{words}{}", super::words::uncapitalized(first));
    }
}

/// Whether Oracle text says `condition` after the instruction it holds for: "You may play the
/// exiled card ... if a library has twenty or fewer cards in it.", and "Draw a card if it was
/// attacking. Otherwise, [this] deals 1 damage to each opponent."
fn trails(condition: Condition, otherwise: Option<&Effect>) -> bool {
    if otherwise.is_some() {
        matches!(
            condition,
            Condition::Is(Objects::TriggeredOn, Filter::Attacking)
        )
    } else {
        matches!(
            condition,
            Condition::CastSpellOfColor(..)
                | Condition::Compare(Amount::Fewest(..), ..)
                | Condition::Compare(Amount::Power(Objects::This), Comparison::Equal, _)
        )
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

/// Whether `condition` asks that a target's power be the greatest among all creatures.
fn greatest_power_of_all(condition: Condition) -> bool {
    let Condition::Compare(
        Amount::Power(Objects::Target(_)),
        Comparison::AtLeast,
        Amount::Greatest(Stat::Power, &Objects::All { zone, filter }),
    ) = condition
    else {
        return false;
    };
    zone == crate::Zone::Battlefield && filter == Filter::Types(crate::Types::CREATURE)
}

/// An action said of another player: "discard a card" becomes "discards a card".
pub(super) fn third_person(action: &str) -> String {
    match action.split_once(' ') {
        Some((verb, rest)) => format!("{verb}s {rest}"),
        None => format!("{action}s"),
    }
}
