//! How the clauses of an effect are written and joined: a clause about a player
//! ("draw a card", "each opponent loses 2 life"), an instruction you carry out on objects
//! ("destroy target creature"), and two instructions joined by ", then".

use super::Ctx;
use super::joins::{
    continues_with_then, joined_by_and, joined_by_then, push_joined, starts_sentence_with_then,
};
use super::words::{colors, list};
use crate::PlayerDesignation::CitysBlessing;
use crate::effect::{
    Amount, Condition, Effect, Objects, Players, PutTo, Regeneration, Span, Taken, Tally,
};
use crate::filter::Filter;
use crate::ids::TurnStep;
use crate::target::TargetKind;
use crate::trigger::TriggerEvent;

mod any_number;
pub use any_number::render_any_number;
mod chosen;
mod exile;
mod instead;
mod named_x;
mod plays;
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
            (None, false) if state_you && !continued => format!("you {base}{rest}"),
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
        let plain = player == Players::You && !self.may && !self.continued && !self.state_you;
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
            | Players::Unable
            | Players::EachOther(_)) => self.player(other),
        };
        let mut clauses = self.effect(effect);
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
        let additional = self
            .trigger
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::Step(TurnStep::Draw)));
        // "Whenever an opponent draws their second card each turn, you draw two cards." After
        // "if you do", which has said who acts, it is "draw a card" again (Mind's Eye).
        self.state_you |= !self.after_if_you_do
            && self.trigger.is_some_and(|trigger| {
                matches!(trigger.event, TriggerEvent::Draws(_))
                    && trigger.whose == Players::EachOpponent
            });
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
        // After a clause about another player, the outcome of a condition about a card says
        // who acts: "If a card with the chosen name was milled this way, you draw two cards."
        // "If they do, you create a Lander token": another player paid, so "you" is said.
        let state_you = self.other_subject && matches!(condition, Condition::HasChosenName(_))
            || did
                && matches!(previous, Some(Effect::Unless { player, .. }) if *player != Players::You);
        // "You may play the exiled card ... if a library has twenty or fewer cards in it."
        let trailing = otherwise.is_none()
            && matches!(
                condition,
                Condition::CastSpellOfColor(..) | Condition::Compare(Amount::Fewest(..), ..)
            );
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
            prefix(&mut more, "otherwise, ");
            clauses.extend(more);
        }
        self.state_you = false;
        clauses
    }

    /// Each instruction's clauses in turn, with adjacent instructions joined where Oracle
    /// text puts them in one sentence.
    pub(super) fn sequence(&mut self, effects: &[Effect]) -> Vec<String> {
        if let Some(clauses) = self
            .optional_cost(effects)
            .or_else(|| Self::choose_exiled_to_play(effects))
            .or_else(|| self.exile_until_then_bottom(effects))
            .or_else(|| self.counters_named_x(effects))
            .or_else(|| self.exile_run(effects))
            .or_else(|| self.play_from_library_top(effects))
            .or_else(|| self.revealed_by_each(effects))
            .or_else(|| self.revealed_to_hand(effects))
            .or_else(|| self.may_instead_after_clash(effects))
            .or_else(|| self.revealed_then(effects))
            .or_else(|| self.look_and_take(effects))
            .or_else(|| self.cast_exiled_then_hand(effects))
            .or_else(|| self.repeat_on_exiled(effects))
            .or_else(|| self.each_player_steps(effects))
            .or_else(|| self.chosen_and_acted_on(effects))
            .or_else(|| self.tap_others_and_lock_untap(effects))
            .or_else(|| self.fight_named_before(effects))
            .or_else(|| self.if_you_did_not(effects))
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
            .or_else(|| self.self_counter_and_draw(effects))
            .or_else(|| self.add_each_kind(effects))
        {
            return vec![clause];
        }
        let mut clauses: Vec<String> = Vec::new();
        clauses.extend(self.choose_unmentioned_target(effects));
        let mut previous: Option<&Effect> = None;
        let mut remaining = effects;
        while let [effect, rest @ ..] = remaining {
            if let Some((clause, count)) = self.join_player_instructions(previous, remaining) {
                let (joined, rest) = remaining.split_at(count);
                clauses.push(clause);
                previous = joined.last();
                remaining = rest;
                continue;
            }
            remaining = rest;
            if let [next, rest @ ..] = remaining
                && let Some(clause) = self.join_pair(previous, effect, next)
            {
                remaining = rest;
                let then = previous.is_some_and(|before| joined_by_then(before, effect));
                push_joined(&mut clauses, clause, then);
                previous = None;
                continue;
            }
            let then = previous.is_some_and(|before| continues_with_then(before, effect));
            let and = previous.is_some_and(|before| joined_by_and(before, effect, rest.first()));
            // "Draw three cards. Then discard two cards unless you discard a basic land
            // card": an instruction Oracle would join with ", then" starts a sentence of its
            // own with "Then" when an "unless" follows it.
            let then_unless = previous.is_some_and(|before| {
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
            self.continued = ((then && !matches!(effect, Effect::GainLife { .. })) || joined_gain)
                && previous.and_then(subject_of) == subject_of(effect);
            let mut more = self.sequence_step(previous, effect, clauses.is_empty());
            self.continued = false;
            self.state_you = false;
            if then
                && let Some(last) = clauses.last_mut()
                && !more.is_empty()
            {
                last.push_str(", then ");
                last.push_str(&more.remove(0));
            } else if and
                && let Some(last) = clauses.last_mut()
                && !more.is_empty()
            {
                last.push_str(" and ");
                last.push_str(&more.remove(0));
            }
            if (then_unless
                || previous.is_some_and(|before| starts_sentence_with_then(before, effect)))
                && let Some(first) = more.first_mut()
            {
                *first = format!("then {first}");
            }
            clauses.extend(more);
            previous = Some(effect);
        }
        clauses
    }

    /// Renders two adjacent instructions when their combined wording depends on both.
    fn join_pair(
        &mut self,
        previous: Option<&Effect>,
        effect: &Effect,
        next: &Effect,
    ) -> Option<String> {
        self.hidden_put(effect, next)
            .or_else(|| self.chosen_attach(effect, next))
            .or_else(|| self.chapter_self_return(effect, next))
            .or_else(|| self.any_number_and(effect, next))
            .or_else(|| self.chosen_put(previous, effect, next))
            .or_else(|| self.chosen_hand_from_among(previous, effect, next))
            .or_else(|| self.chosen_exile(effect, next))
            .or_else(|| self.up_to_one_exiled(effect, next))
            .or_else(|| self.exile_two_targets(effect, next))
            .or_else(|| self.chosen_return_to_hand(effect, next))
            .or_else(|| self.chosen_at_random(effect, next))
            .or_else(|| self.chosen_put_on_top(effect, next))
            .or_else(|| self.chosen_and_graveyard_exiled(effect, next))
            .or_else(|| self.discard_up_to_then_draw(effect, next))
            .or_else(|| self.revealed_hand_discard_all(effect, next))
            .or_else(|| self.grant_hexproof_together(effect, next))
            .or_else(|| self.shuffle_then_mill(effect, next))
            .or_else(|| self.counter_on_one_of_targets(effect, next))
    }

    /// Render an instruction whose wording can depend on the preceding instruction.
    #[allow(clippy::too_many_lines)] // One match, an arm per pair of instructions.
    fn sequence_step(
        &mut self,
        previous: Option<&Effect>,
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
        match (previous, effect) {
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
            // After a copy "that's tapped and attacking", "it" could be the creature copied, so
            // Oracle says "the token": "Exile the token at end of combat."
            (
                Some(Effect::CreateCopies {
                    count,
                    arrival:
                        crate::Arrival {
                            attacking: Some(_), ..
                        },
                    ..
                }),
                Effect::Delay {
                    ability,
                    object: Some(Objects::Those),
                    ..
                },
            ) => {
                self.carried_the_tokens = true;
                let clauses = self.delay_for_tokens(*ability, *count);
                self.carried_the_tokens = false;
                clauses
            }
            (
                Some(Effect::CreateCopies { count, .. } | Effect::CreateTokens { count, .. }),
                Effect::Delay {
                    ability,
                    object: Some(Objects::Those),
                    ..
                },
            ) => self.delay_for_tokens(*ability, *count),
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
            // "Untap that creature." names the creature just taken or given a bonus.
            (
                Some(Effect::Modify {
                    objects: Objects::Target(taken),
                    modifications:
                        [crate::Modification::Control | crate::Modification::ModifyPt(..)],
                    ..
                }),
                Effect::Untap(Objects::Target(untapped)),
            ) if taken == untapped
                && self.targets.get(taken.index()) == Some(&crate::TargetSpec::creature()) =>
            {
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
        let plural = self.is_plural(objects);
        let clause = self.clause(Players::You, verb, |c| {
            format!("{}{rest}", c.moved(objects))
        });
        self.plural = plural;
        clause
    }

    /// Objects an instruction moves: a whole zone is "all cards from target player's
    /// library".
    pub(super) fn moved(&mut self, objects: Objects) -> String {
        match objects {
            // "Exile target player's graveyard": a graveyard is named whole.
            Objects::InZoneOf {
                zone: crate::Zone::Graveyard,
                players,
                filter: crate::Filter::Any,
            } => {
                let several = matches!(*players, Players::Target(n) if self.target_is_plural(n));
                let graveyard = if several { "graveyards" } else { "graveyard" };
                format!("{} {graveyard}", self.possessive(*players))
            }
            // Rest in Peace's and Farewell's "exile all graveyards".
            Objects::All {
                zone: crate::Zone::Graveyard,
                filter: crate::Filter::Any,
            } => "all graveyards".to_owned(),
            Objects::InZoneOf {
                zone,
                players,
                filter: crate::Filter::Any,
            } => format!(
                "all cards from {} {}",
                self.possessive(*players),
                super::filters::zone_name(zone)
            ),
            other @ (Objects::This
            | Objects::Target(_)
            | Objects::AttachedTo
            | Objects::Those
            | Objects::Each
            | Objects::LastOfThose
            | Objects::Sacrificed
            | Objects::DestroyedBySpell
            | Objects::TriggeredOn
            | Objects::TriggeredOnIn(_)
            | Objects::ThisIn(_)
            | Objects::Granter
            | Objects::ExiledWithThis
            | Objects::Pair
            | Objects::And(..)
            | Objects::LibraryTop { .. }
            | Objects::Matching(..)
            | Objects::ExceptThose(_)
            | Objects::PutOntoBattlefieldWithThis
            | Objects::Convoked
            | Objects::WasAttachedToThis(_)
            | Objects::RevealedBy(_)
            | Objects::DrawnThisTurn(_)
            | Objects::Carried
            | Objects::CarriedYouControl
            | Objects::All { .. }
            | Objects::InZoneOf { .. }
            | Objects::CardsIn { .. }
            | Objects::Everywhere(_)
            | Objects::Paid(_)
            | Objects::Other(_)) => self.taken_from(other),
        }
    }

    /// Objects an instruction takes from where they are, as in "exile target creature card
    /// from a graveyard" or "you may cast target sorcery card from your graveyard".
    pub(super) fn taken_from(&mut self, objects: Objects) -> String {
        let own = self.own_graveyard_target(objects);
        let first_graveyard_target = matches!(objects, Objects::Target(spec) if
            self.mentioned.get(spec.index()) == Some(&false)
                && self.targets.get(spec.index()).is_some_and(|t| t.kind == TargetKind::GraveyardCard));
        let mut said = self.objects(objects);
        // "Target creature card from defending player's graveyard", whose filter names the
        // graveyard's owner.
        if first_graveyard_target
            && let Objects::Target(spec) = objects
            && (self.targets.get(spec.index())).is_some_and(|t| t.filter.reads_defending_player())
        {
            said = said.replacen(" they own", "", 1);
            said.push_str(" from defending player's graveyard");
        }
        if own {
            return said.replacen(" in your graveyard", " from your graveyard", 1);
        }
        if first_graveyard_target && !said.ends_with(" graveyard") {
            // "Exile up to X target cards from graveyards": X targets may come from several.
            let several = matches!(objects, Objects::Target(spec)
                if self.targets.get(spec.index())
                    .is_some_and(|t| t.up_to_x || t.exactly_x || t.up_to_carried));
            said.push_str(if several {
                " from graveyards"
            } else {
                " from a graveyard"
            });
        }
        said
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

/// An action said of another player: "discard a card" becomes "discards a card".
pub(super) fn third_person(action: &str) -> String {
    match action.split_once(' ') {
        Some((verb, rest)) => format!("{verb}s {rest}"),
        None => format!("{action}s"),
    }
}
