//! How the clauses of an effect are written and joined: a clause about a player
//! ("draw a card", "each opponent loses 2 life"), an instruction you carry out on objects
//! ("destroy target creature"), and two instructions joined by ", then".

use super::Ctx;
use super::joins::{
    continues_with_then, joined_by_then, push_joined, reorders, starts_sentence_with_then,
};
use super::named::after_subject;
use super::shared_subject::join_shared_subject;
use super::this_way::chosen_color_life;
use crate::Join;
use crate::effect::{
    Condition, Effect, FaceDownEffect, KeywordEffect, Objects, Players, PutTo, Taken,
};
use crate::filter::Filter;
use crate::{Duration, Modification};
use vellum_card::ManaGain;

mod absent_ability;
mod any_number;
mod before_return;
pub use any_number::render_any_number;
mod chosen;
mod chosen_exiles;
mod chosen_returned;
mod conditional;
mod conditionals;
mod delayed_tokens;
mod drained_mana;
mod exchange;
mod exile;
mod exiled_from_hand;
pub(in crate::render) mod for_each;
mod instead;
mod looks;
mod mastery;
mod moved;
mod named_x;
mod offered_payments;
mod one_or_more;
pub(super) mod pairs;
mod players;
mod plays;
mod plot_one;
mod proliferated;
mod riders;
mod said_once;
mod shapes;
mod shared_count;
mod subject;
mod unless;

pub(super) use subject::subject_of;

impl Ctx {
    /// Each instruction's clauses in turn, with adjacent instructions joined where Oracle
    /// text puts them in one sentence.
    #[allow(clippy::too_many_lines)] // One chain of joins, then one loop over them.
    pub(super) fn sequence(&mut self, effects: &[Effect]) -> Vec<String> {
        // [`Effect::OwnersPut`] has no words of its own, and the sentences below read the steps
        // beside one another, so they read the instruction inside it.
        if effects.iter().any(|e| matches!(e, Effect::OwnersPut(_))) {
            let steps: Vec<Effect> = (effects.iter())
                .map(|effect| match *effect {
                    Effect::OwnersPut(inner) => *inner,
                    other => other,
                })
                .collect();
            return self.sequence(&steps);
        }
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
        if let Some(clauses) = self
            .proliferated(effects)
            .or_else(|| self.mana_drained_for_later(effects))
            .or_else(|| self.lose_and_discard_alike(effects))
            .or_else(|| self.keyword_counter_process(effects))
            .or_else(|| self.whole_shape(effects))
            .or_else(|| self.whole_passage(effects))
            .or_else(|| self.return_after_last_counter(effects))
            .or_else(|| chosen_color_life(effects))
            .or_else(|| self.chosen_wordings(effects))
            .or_else(|| self.product_for_each_player(effects))
            .or_else(|| self.optional_cost(effects))
            .or_else(|| self.exile_from_hand_or_battlefield(effects))
            .or_else(|| self.exile_a_card_to_copy(effects))
            .or_else(|| self.chosen_before_either_branch(effects))
            .or_else(|| Self::choose_exiled_to_play(effects))
            .or_else(|| self.exile_until_then_bottom(effects))
            .or_else(|| self.counters_named_x(effects))
            .or_else(|| self.draw_for_control_given(effects))
            .or_else(|| Self::play_linked_top(effects))
            .or_else(|| self.one_cast_of_each_top(effects))
            .or_else(|| self.one_cast_of_your_top(effects))
            .or_else(|| self.exile_run(effects))
            .or_else(|| self.play_from_library_top(effects))
            .or_else(|| self.bury_then_damage(effects))
            .or_else(|| self.excess_then(effects))
            .or_else(|| self.draw_and_reveal(effects))
            .or_else(|| super::revealed::chosen_to_hand(effects))
            .or_else(|| self.revealed_by_each(effects))
            .or_else(|| super::revealed::named_by_each(effects))
            .or_else(|| self.parleyed(effects))
            .or_else(|| self.revealed_to_hand(effects))
            .or_else(|| self.revealed_and_sorted(effects))
            .or_else(|| self.revealed_until_then_bottomed(effects))
            .or_else(|| self.target_reveals_until_then_bottomed(effects))
            .or_else(|| self.revealed_until_then_suspended(effects))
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
            .or_else(|| self.any_number_tapped(effects))
            .or_else(|| self.counted_this_way(effects))
            .or_else(|| Self::chosen_by_each_together(effects))
            .or_else(|| self.chosen_and_acted_on(effects))
            .or_else(|| self.tap_others_and_lock_untap(effects))
            .or_else(|| self.locked_and_shrunk(effects))
            .or_else(|| self.fight_named_before(effects))
            .or_else(|| self.taken_by_attacker(effects))
            .or_else(|| self.if_you_did_not(effects))
            .or_else(|| self.any_number_sacrificed_then_sought(effects))
            .or_else(|| self.any_number_sacrificed_then_exiled(effects))
            .or_else(|| self.any_number_moved_then_counted(effects))
            .or_else(|| self.any_number_exiled_then_token_each(effects))
            .or_else(|| self.exiled_then_counters_by_its_power(effects))
            .or_else(|| self.returned_of_your_color(effects))
            .or_else(|| self.counters_then_untap_them(effects))
            .or_else(|| self.discard_any_number_then_investigate(effects))
            .or_else(|| self.reveal_from_hand_or_top(effects))
            .or_else(|| self.any_number_from_milled(effects))
            .or_else(|| self.one_of_each_from_milled(effects))
            .or_else(|| self.opponents_choice_returned(effects))
            .or_else(|| self.any_number_sacrificed_then_matched(effects))
            .or_else(|| self.any_number_exiled_then_reflexive(effects))
            .or_else(|| self.one_or_more_then_reflexive(effects))
            .or_else(|| self.sacrifice_up_to_then_reflexive(effects))
            .or_else(|| self.former_attachments_moved(effects))
            .or_else(|| self.any_number_returned_attached(effects))
            .or_else(|| self.any_number_attached_and_put(effects))
            .or_else(|| self.copy_then_return_spell(effects))
            .or_else(|| self.copy_one_of_the_targets(effects))
            .or_else(|| self.draw_for_each_who_did_not_discard(effects))
            .or_else(|| self.said_together(effects))
            .or_else(|| self.two_tokens(effects))
            .or_else(|| super::listed_bonuses::listed_bonuses(effects))
        {
            return clauses;
        }
        if let Some(clause) = self
            .control_and_haste(effects)
            .or_else(|| self.token_hastes_and_attacks(effects))
            .or_else(|| self.token_attacks_this_combat(effects))
            .or_else(|| self.chosen_attack_next_turn(effects))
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
                .take_while(|effect| matches!(effect, Effect::Mana(ManaGain::OfKind { .. })))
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
                // A third instruction the pair's clause already said.
                remaining = match rest {
                    [third, after @ ..] if Ctx::said_with_the_other(Some(next), third) => after,
                    _ => rest,
                };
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
                        && let Some(rest) = ["it", "them", &self.this]
                            .iter()
                            .find_map(|subject| after_subject(&added, subject))
                        && ["can ", "can't ", "must ", "gains ", "doesn't "]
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
        if let Some(clauses) = self
            .after_choice(previous, effect)
            .or_else(|| self.drawn_for_destroyed(previous, effect).map(|c| vec![c]))
            .or_else(|| {
                (self.milled_this_way || matches!(previous, Some(Effect::Mill { .. })))
                    .then(|| self.put_each_milled(effect).map(|c| vec![c]))
                    .flatten()
            })
            .or_else(|| self.delayed_for_made_tokens(made, effect))
            .or_else(|| self.arrival_then_reflexive(previous, effect))
            .or_else(|| self.counters_then_modify_same(previous, effect))
            .or_else(|| previous.and_then(|previous| self.answered(previous, effect)))
        {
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
            // "Target opponent gains control of ~. When they do, ...".
            (
                Some(Effect::Modify {
                    // Only of the source: "you may have target opponent gain control of
                    // target permanent ... When you do" is the controller's doing.
                    objects: Objects::This,
                    modifications: [Modification::ControlBy(whom)],
                    ..
                }),
                &Effect::Reflexive {
                    condition: Some(Condition::Did),
                    ability,
                    carrying: None,
                    ..
                },
            ) if matches!(**whom, Players::Target(_)) => {
                // The reflexive ability is joined and worded by its own marks.
                let own = self
                    .face
                    .and_then(|face| face.wording_of(face.abilities.get(ability.index())?));
                let saved = own.map(|own| {
                    (
                        self.wording.replace(own),
                        std::mem::take(&mut self.joins_written),
                    )
                });
                let clauses = self.reflexive_led("they do", ability, false);
                if let Some((wording, written)) = saved {
                    (self.wording, self.joins_written) = (wording, written);
                }
                clauses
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
            // "Attacking creatures get +1/+1 until end of turn. If [condition], untap those creatures
            // and they get an additional +2/+2 until end of turn."
            (
                Some(Effect::Modify {
                    modifications: [Modification::ModifyPt(..)],
                    duration: Duration::EndOfTurn,
                    ..
                }),
                Effect::If {
                    then:
                        Effect::Sequence(
                            [
                                Effect::Untap(Objects::Those),
                                Effect::Modify {
                                    objects: Objects::Those,
                                    modifications: [Modification::ModifyPt(..)],
                                    duration: Duration::EndOfTurn,
                                },
                            ],
                        ),
                    otherwise: None,
                    ..
                },
            ) => {
                let clauses = self.effect(effect);
                let [untap, grow] = clauses.as_slice() else {
                    return clauses;
                };
                let untap = untap.replacen("untap them", "untap those creatures", 1);
                vec![format!(
                    "{untap} and {}",
                    grow.replacen(" get ", " get an additional ", 1)
                )]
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
                Some(Effect::Keyword(crate::KeywordEffect::FaceDown(
                    crate::FaceDownEffect::ExileFaceDownSeenBy {
                        viewer,
                        cards: Objects::LibraryTop { count, .. },
                    },
                ))),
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
            (Some(&Effect::MayPayUpTo { cost, most: 2, .. }), then @ Effect::If { .. })
                if let Some(clauses) = self.paid_once_or_not(cost, then) =>
            {
                clauses
            }
            // "You may cast target card ... When you cast that spell, ..."
            (
                Some(Effect::MayCast { .. }),
                Effect::Reflexive {
                    condition: Some(Condition::Did),
                    ability,
                    carrying,
                    ..
                },
            ) => self.reflexive_of_cast(*ability, *carrying),
            // "Look at the top card of your library, then exile it face down", which the player who
            // has looked at it may go on doing, as reminder text says.
            (
                Some(&Effect::LookAt {
                    player: Players::You,
                    cards: looked,
                }),
                Effect::Keyword(KeywordEffect::FaceDown(
                    keyword @ FaceDownEffect::ExileFaceDownLinkedSeenBy {
                        cards: cards @ Objects::Those,
                        viewer: Players::You,
                    },
                )),
            ) => {
                // A card from each opponent's library is one of "those cards".
                if let Objects::LibraryTop { players, .. } = looked {
                    self.plural |= matches!(players, Players::EachOpponent | Players::EachPlayer);
                }
                vec![self.exile_face_down(*keyword, *cards)]
            }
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
            // A wrong guess allowed the cast: "If you don't cast a spell this way, investigate."
            (
                Some(Effect::If {
                    condition: Condition::Did,
                    then: Effect::MayCast { .. },
                    otherwise: None,
                }),
                Effect::If {
                    condition: Condition::Not(Condition::Did),
                    then,
                    otherwise: None,
                },
            ) => {
                let mut clauses = self.effect(then);
                prefix(&mut clauses, "if you don't cast a spell this way, ");
                clauses
            }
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
            _ => self
                .follow_previous(previous, effect)
                .unwrap_or_else(|| self.effect_after(previous, effect)),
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
