//! One template per [`Effect`] ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)):
//! "The controller of the spell or ability follows its instructions in the order written."
//!
//! [`Ctx::effect`] names every instruction once and hands it to the template for its kind:
//! nested ones here, moves (`moves.rs`, `zones.rs`), resources (`resources.rs`), permissions
//! (`permissions.rs`), copies (`copies.rs`), continuous effects (`modify.rs`), damage
//! (`prevention.rs`), and turns (`phases.rs`).

use super::words::duration_suffix;
use super::{Ctx, conditions::time_of_day};
use crate::effect::{Amount, Effect, Objects, Players};
use vellum_card::{CounterEffect, DamageInstruction, TurnEffect};

mod casting;
mod changed;
pub(in crate::render) mod choose;
mod chosen_exactly;
mod control;
pub(super) use control::name_exiled_spell;
mod counters;
mod damage_from;
mod gains;
mod library;
mod may;
mod offers;
mod payments;
mod player_counters;
mod repeat;
mod unless;
mod values;

pub(super) use changed::says_nothing;

impl Ctx {
    pub(super) fn effect_clauses(&mut self, effect: &Effect) -> Vec<String> {
        let dealt_damage_before = std::mem::take(&mut self.dealt_damage_this_way);
        if matches!(effect, Effect::Sequence(_) | Effect::ExiledInstead { .. })
            || super::rules::requirements::makes_those_attack(effect)
            || matches!(*effect, Effect::Tap(objects) if values::creatures_of_those(objects))
            || matches!(
                *effect,
                Effect::CreateTokens { count: crate::effect::Amount::Count(objects), .. }
                    if values::creatures_of_those(*objects)
            )
        {
            self.dealt_damage_this_way = dealt_damage_before;
        }
        match *effect {
            // A card says only the choice before a `ChooseFor`: "Choose a creature card".
            Effect::MarkAbilityUsed
            | Effect::ChooseFor(_)
            | Effect::LinkPlayer(_)
            | Effect::LinkChosen
            | Effect::NoteLifeLost => Vec::new(),
            Effect::ForLinkedPlayer(inner) | Effect::OwnersPut(inner) => self.effect_clauses(inner),
            Effect::GainLinkedLife => {
                vec!["you gain life equal to the life you lost when it entered".to_owned()]
            }
            Effect::Keyword(keyword) => self.keyword_effect(keyword),
            Effect::OnStack(instruction) => self.on_stack(instruction),
            Effect::Proliferate => vec!["proliferate".to_owned()],
            Effect::LoseLifeUnlessEach {
                players,
                times,
                life,
                cost,
            } => vec![self.lose_unless_each(players, *times, life, cost)],
            Effect::ItBecomes(time) => vec![format!("it becomes {}", time_of_day(time))],
            Effect::ChangeSpeed { player, by } => vec![self.speed_change(player, by)],
            // Instructions that hold others.
            Effect::Sequence(effects) => self
                .opponent_takes_one(effects)
                .or_else(|| self.printed_sequence(effects))
                .unwrap_or_else(|| self.sequence_bounding_x(effects)),
            Effect::If {
                condition,
                then,
                otherwise,
            } => self
                .counter_permanent_to_cast(condition, then, otherwise)
                .or_else(|| self.aura_moved_to_another(condition, then, otherwise))
                .or_else(|| self.destroyed_if_it_is(condition, then, otherwise))
                .or_else(|| {
                    Self::countered_if_named_elsewhere(condition, then)
                        .filter(|_| otherwise.is_none())
                })
                .or_else(|| self.paid_tokens_arrive(condition, then, otherwise))
                .or_else(|| self.sacrificed_while_theirs(condition, then, otherwise))
                .or_else(|| self.exactly_chosen(condition, then, otherwise))
                .or_else(|| {
                    let search = self.searches_for_an_additional_card(condition, then, otherwise);
                    search.map(|said| vec![said])
                })
                .or_else(|| self.retargeted_if_aimed(condition, then, otherwise))
                .or_else(|| {
                    let exchange = self.exchanged_power(condition, then);
                    exchange
                        .filter(|_| otherwise.is_none())
                        .map(|said| vec![said])
                })
                .unwrap_or_else(|| self.conditional(condition, then, otherwise, None)),
            Effect::May { player, effect } => self.may(player, effect),
            Effect::Unless { .. } | Effect::UnlessAny { .. } => self.unless_form(effect),
            Effect::EachMayPay {
                players,
                cost,
                then_unpaid,
            } => self.each_may_pay(players, cost, then_unpaid),
            Effect::ForEachPlayer { .. } => self.each_player(effect),
            Effect::ForEachObject { objects, effect } => self.for_each_object(objects, effect),
            Effect::ForEachTarget { spec, effect } => self.for_each_target(spec, effect),
            Effect::ForEachColor(body) => self.for_each_color(body),
            Effect::OneOf(effects) => self.one_of_instructions(effects),
            Effect::Repeat { player, body, stop } => self.repeat(player, body, stop),
            Effect::Choose {
                player,
                among,
                optional,
                ..
            } => self.choose(player, among, optional),
            Effect::ChooseCards {
                player,
                among,
                count,
                limit,
                prompt,
            } => self.choose_cards(player, among, count, (limit, prompt)),
            Effect::ChooseValue {
                player,
                kind,
                among,
            } => vec![self.choose_value_noting_type(player, kind, among)],
            Effect::Choice(choice) => vec![self.choice(&choice)],
            Effect::ChooseAtRandom(among) => self.choose_at_random(among),
            Effect::ChooseRandomUpTo { among, count } => self.choose_randoms(among, count),
            Effect::WithSavedCount(count, body) => self.with_saved_count(*count, body),
            // Spells on the stack.
            Effect::Counter(spells) => vec![self.counters_target(spells)],
            Effect::CounterInto { spells, zone } => self.counter_into(spells, zone),
            Effect::CopySpell {
                spells,
                count,
                except,
                new_targets,
                controller,
            } => self.copy_spell(spells, count, except, new_targets, controller),
            // "Regenerate each creature you control": each gets its own shield.
            Effect::Regenerate(objects @ Objects::All { .. }) => {
                vec![format!("regenerate {}", self.each_of(objects))]
            }
            Effect::Regenerate(objects) => {
                vec![self.acts(("regenerate", "regenerates"), objects, "")]
            }
            Effect::RegenerateThen(regenerate) => self.regenerates_then(regenerate),
            Effect::RemoveAllDamage(objects) => {
                let what = self.objects(objects);
                vec![format!("all damage already dealt to {what} is healed")]
            }
            Effect::Tap(objects) => vec![self.tap(objects)],
            Effect::Untap(objects) => vec![self.acts(("untap", "untaps"), objects, "")],
            Effect::PhaseOut(objects) => vec![self.phase_out(objects)],
            Effect::PhaseOutUntilThisLeaves { objects, tapped } => {
                self.phase_out_until_this_leaves(objects, tapped)
            }
            Effect::SkipNextUntap(objects) => vec![self.skip_next_untap(objects)],
            Effect::SwapTapped(objects) => vec![self.swap_tapped(objects)],
            Effect::Unattach(objects) => vec![format!("unattach {}", self.objects(objects))],
            Effect::ExiledInstead { objects, of } => vec![self.exiled_instead(objects, of)],
            Effect::Goad(objects @ Objects::All { .. }) => {
                let goad = format!("goad {}", self.each_of(objects));
                self.goaded_this_way = true;
                vec![goad]
            }
            Effect::Goad(objects) => {
                let goad = self.goad(objects);
                self.goaded_this_way = true;
                vec![goad]
            }
            Effect::SetPrepared { objects, prepared } => {
                vec![self.set_prepared(objects, prepared)]
            }
            Effect::ReattachAura { aura } => vec![format!(
                "attach {} to another permanent it can enchant",
                self.objects(aura)
            )],
            Effect::ReattachEachToChosenOpponent(auras) => vec![format!(
                "for {}, attach it to an opponent of your choice",
                self.each_of(auras)
            )],
            Effect::AttachToPlayer { aura, player } => {
                let rest = format!(" to {}", self.player(player));
                vec![self.acts(("attach", "attaches"), aura, &rest)]
            }
            Effect::PutOntoAttachedToPlayer { cards, player } => {
                let player = self.player(player);
                vec![format!(
                    "return {} to the battlefield attached to {player}",
                    self.objects(cards)
                )]
            }
            Effect::Attach { objects, to } => {
                let host = self.attach_host(to);
                let rest = format!("{} to {host}", super::attached::attached_from(objects));
                vec![self.acts(("attach", "attaches"), objects, &rest)]
            }
            Effect::EquipPlaneswalker(to) => vec![self.equips_planeswalker(to)],
            Effect::SacrificeAndReturn {
                sacrifice,
                give_back,
            } => vec![
                format!(
                    "choose {} and {}",
                    self.objects(sacrifice),
                    self.objects(give_back)
                ),
                "if both targets are still legal as this ability resolves, that player \
                 simultaneously sacrifices the artifact and returns the artifact card to the \
                 battlefield"
                    .to_owned(),
            ],
            Effect::ExchangeControl(first, second) => (self.exchange_with_chosen(second))
                .unwrap_or_else(|| vec![self.exchange_control(first, second)]),
            Effect::ExchangeRulesText(first, second, duration) => {
                self.exchange_rules_text(first, second, duration)
            }
            Effect::ExchangeLife { with } => vec![self.life_exchange(with)],
            Effect::ExchangeLifeAndPower { player, object } => {
                vec![self.life_and_stat_exchange(player, object, "power")]
            }
            Effect::ExchangeLifeAndToughness { player, object } => {
                vec![self.life_and_stat_exchange(player, object, "toughness")]
            }
            Effect::ExchangeLifeBetween(players) => vec![self.life_exchange_between(players)],
            Effect::Damage(
                DamageInstruction::DealDamageSplit { .. }
                | DamageInstruction::DamageTargetAndCreatures { .. },
            ) => self.any_split(effect),
            Effect::Damage(DamageInstruction::DealDamageFromExcess { from, to, amount }) => {
                let mut clauses =
                    self.effect_clauses(&Effect::Damage(DamageInstruction::DealDamageFrom {
                        from,
                        to,
                        amount,
                    }));
                clauses.push(
                    "excess damage is dealt to that creature's controller instead".to_owned(),
                );
                clauses
            }
            Effect::Damage(DamageInstruction::DealDamageFrom { from, to, amount }) => {
                self.damage_from(from, to, amount)
            }
            Effect::Damage(DamageInstruction::DealDamageToThemselves(objects)) => {
                vec![self.damage_to_themselves(objects)]
            }
            Effect::Damage(DamageInstruction::DealDamageByEach(sources, to, amount)) => {
                vec![self.damage_by_each(sources, to, amount)]
            }
            Effect::Fight(..) | Effect::MutualDamage { .. } => self.fights(effect),
            Effect::Transform(objects) => vec![self.acts(("transform", "transforms"), objects, "")],
            // "Them" are this object and its partner, which the ability's condition named.
            Effect::Meld(_) => vec![self.meld_text()],
            Effect::MeldAttacking(_) => vec![
                self.meld_text(),
                "it enters tapped and attacking".to_owned(),
            ],
            Effect::Flip(objects) => vec![self.acts(("flip", "flips"), objects, "")],
            Effect::BecomeBlocked(objects) => {
                vec![format!("{} becomes blocked", self.objects(objects))]
            }
            Effect::ReturnFlipped(cards) => {
                vec![self.acts(("return", "returns"), cards, " to the battlefield flipped")]
            }
            Effect::ReturnWithLandsTapped(cards) => {
                vec![format!(
                    "{}. If a land enters this way, it enters tapped",
                    self.acts(
                        ("return", "returns"),
                        cards,
                        " to the battlefield under their owner's control",
                    )
                )]
            }
            Effect::TurnFaceUp(objects) => {
                vec![self.acts(("turn", "turns"), objects, " face up")]
            }
            Effect::TurnFaceDown(objects) => {
                vec![self.acts(("turn", "turns"), objects, " face down")]
            }
            Effect::Doors { rooms, how } => self.doors(rooms, how),
            Effect::Explore(objects) => {
                let verb = if self.is_plural(objects) {
                    "explore"
                } else {
                    "explores"
                };
                vec![format!("{} {verb}", self.objects(objects))]
            }
            // The reminder text of mutate, which no card prints as a line of its own.
            Effect::Mutate(objects) => vec![format!(
                "put this spell over or under {}. They mutate into the creature on top plus all \
                 abilities from under it",
                self.objects(objects)
            )],
            // Moves by what happens to an object.
            Effect::Destroy {
                objects,
                regeneration,
            } => {
                let clauses = self
                    .destroy_compared(objects)
                    .unwrap_or_else(|| self.destroy(objects, regeneration));
                self.note_destroyed(objects);
                clauses
            }
            Effect::Exile(objects) | Effect::ExileLinked(objects) => self.exile_clauses(objects),
            Effect::ExileUntilThisLeaves(objects) => {
                let until = format!(" until {} leaves the battlefield", self.this);
                vec![self.acts(("exile", "exiles"), objects, &until)]
            }
            // "Whenever one or more other permanents ... are on the battlefield, their controllers
            // sacrifice them."
            Effect::Sacrifice(Objects::Other(Objects::All { filter, .. }))
                if self.trigger.is_some_and(|trigger| {
                    matches!(trigger.event, crate::TriggerEvent::State(condition)
                        if super::triggers::others_present(condition) == Some(filter))
                }) =>
            {
                vec!["their controllers sacrifice them".to_owned()]
            }
            Effect::Sacrifice(objects) => self.sacrifice_clauses(objects),
            // "Each player sacrifices two creatures of their choice", but "you sacrifice two lands".
            Effect::SacrificeChosen {
                player,
                filter,
                count,
                distinct_types,
                other,
            } => {
                self.sacrificers = Some(player);
                self.sacrifice_chosen(player, filter, count, distinct_types, other)
            }
            Effect::Keep(keep) => self.keep(keep),
            Effect::ReturnToHand(objects) => super::commanders::recovered(objects)
                .or_else(|| self.return_attached_to_target(objects))
                .map_or_else(|| self.return_to_hand(objects), |said| vec![said]),
            Effect::PutIntoGraveyard(objects) => self.put_into_graveyard(objects),
            Effect::ReturnToBattlefield(Objects::ExceptThose(&Objects::All {
                zone: crate::Zone::Graveyard,
                filter,
            })) => vec![self.each_returns_the_rest(filter)],
            Effect::ReturnToBattlefield(objects) => {
                self.return_to_battlefield(objects, false, None)
            }
            Effect::ReturnTransformed {
                cards,
                tapped,
                under,
                counters,
            } => self.return_transformed(cards, tapped, under, counters),
            Effect::ReturnTransformedAttached(how) => self.return_transformed_attached(how),
            Effect::Search { .. } if self.searches_into_a_pile(effect).is_some() => {
                self.searches_into_a_pile(effect).unwrap_or_default()
            }
            Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Wish { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::ExileUntil { .. }
            | Effect::Discover { .. }
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::Dig { .. }
            | Effect::Fateseal { .. }
            | Effect::LookAt { .. }
            | Effect::Reveal(..)
            | Effect::ManifestDread(..)
            | Effect::Manifest(..)
            | Effect::Mill { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. } => self.library_clauses(effect),
            Effect::Bring(bring) => self.bring(&bring),
            // Moves by where an object goes, and looks at hidden cards.
            Effect::PutOntoBattlefield(onto) => self
                .additional_counters_if(onto)
                .or_else(|| self.enters_with_additional_each(onto))
                .or_else(|| self.puts_what_searches_found(onto))
                .unwrap_or_else(|| vec![self.put_onto(onto)]),
            Effect::PutOntoAttached { put, host } => self.attached_to_chosen(put, host),
            // The owners put them there, since the cards may be several players'.
            Effect::PutIntoLibrary {
                objects: Objects::ExiledWithThis,
                position: crate::LibraryPosition::BottomAnyOrder,
            } => vec![format!(
                "the owner of each card exiled with {} puts that card on the bottom of their \
                 library",
                self.this_word()
            )],
            Effect::PutIntoLibrary { objects, position } => {
                self.put_into_library(objects, position)
            }
            Effect::PutBack { player, count } => self.put_from_hand(player, Some(count)),
            Effect::PutAnyOnBottom { player } => self.put_from_hand(player, None),
            Effect::ExchangeZones(exchange) => vec![self.exchange_zones(exchange)],
            Effect::Shuffle { player } => vec![self.shuffle_clause(player)],
            Effect::Amass {
                player,
                army,
                count,
            } => {
                let subtype = super::words::plural(army.subtype.read(&self.words).name());
                self.amassed = true;
                vec![self.clause(player, ("amass", "amasses"), |c| {
                    if matches!(count, Amount::Fixed(_) | Amount::X) {
                        format!("{subtype} {}", c.amount(count))
                    } else {
                        format!("{subtype} X, where X is {}", c.amount(count))
                    }
                })]
            }
            Effect::Airbend(objects) => vec![self.acts(("airbend", "airbends"), objects, "")],
            Effect::Assimilate(o) => vec![self.acts(("assimilate", "assimilates"), o, "")],
            // The keyword action alone: the land it targets is said only by its reminder text.
            // A later instruction about the target says "that land", not "target land" again.
            Effect::Earthbend { target, count } => {
                if let Objects::Target(n) = target {
                    let _said = self.target(n);
                }
                vec![format!("earthbend {}", self.amount(count))]
            }
            // What a player gets, loses or counts out.
            Effect::Draw { player, count } => vec![self.draw(player, count)],
            Effect::Discard { player, count } => {
                if matches!(player, Players::EachPlayer | Players::EachOpponent) {
                    self.sacrificers = Some(player);
                }
                self.discard(player, count)
            }
            Effect::DiscardCards(cards) => vec![self.discard_named(cards, None)],
            Effect::DrawUpTo { player, max } => self.draw_up_to(player, max),
            Effect::DiscardUpTo { player, count } => self.discard_up_to(player, count),
            Effect::DiscardAtRandom { player, count } => self.discard_at_random(player, count),
            Effect::DiscardAnyNumberAtRandom { player } => self.discard_any_number(player),
            Effect::FlipCoin(player) => {
                vec![self.clause(player, ("flip", "flips"), |_| "a coin".to_owned())]
            }
            Effect::Throw(throw) => self.throw(throw),
            Effect::RollDie(roll) => vec![self.roll_die(roll)],
            Effect::RollAgain => {
                vec![self.clause(Players::You, ("roll", "rolls"), |_| "again".to_owned())]
            }
            Effect::GainLife { player, amount } => vec![self.gain_life(player, amount)],
            Effect::LoseLife { player, amount } => vec![self.lose_life(player, amount)],
            Effect::NoteLifeTotal(player) => {
                vec![format!("note {} life total", self.possessive(player))]
            }
            Effect::SetLife { player, to } => vec![self.set_life(player, to)],
            // "Create two tapped 4/4 green Beast creature tokens", "... that are attacking".
            Effect::CreateTokens {
                player,
                token,
                count,
                arrival,
            } => vec![self.create_tokens(player, token, count, arrival)],
            Effect::CreateTokensTogether(player, kinds) => {
                vec![self.create_tokens_together(player, kinds)]
            }
            Effect::CreateTokensOfEach {
                player,
                tokens,
                count,
            } => vec![self.create_tokens_of_each(player, tokens, count)],
            Effect::CreateSizedTokens(sized) => vec![self.create_sized_tokens(sized)],
            Effect::CreateTokensWithCounters(made) => vec![self.create_countered_tokens(made)],
            Effect::CreateTokensBlocking(made) => vec![self.create_blocking_tokens(made)],
            Effect::CreateTokensAttachedToPlayer {
                controller,
                token,
                amount,
                attached_to,
            } => {
                let create = self.create_tokens(controller, token, amount, crate::Arrival::NONE);
                let player = self.player(attached_to);
                vec![format!("{create} attached to {player}")]
            }
            Effect::Counters(
                CounterEffect::AddRandomMissingCounter { .. }
                | CounterEffect::AddCounterOfChoice { .. }
                | CounterEffect::DistributeCounters { .. }
                | CounterEffect::DistributeCountersBy { .. }
                | CounterEffect::RemoveAllCounters(..)
                | CounterEffect::RemoveAllCountersFrom(..)
                | CounterEffect::DoubleCounters { .. }
                | CounterEffect::DoublePlayerCounters { .. }
                | CounterEffect::MoveCounter { .. }
                | CounterEffect::MoveOneOfEachMissingCounter { .. }
                | CounterEffect::MoveSomeCounters { .. }
                | CounterEffect::AddCountersToBoth { .. }
                | CounterEffect::AddCounterKinds { .. }
                | CounterEffect::PutCountersOf { .. }
                | CounterEffect::PutOneOfEachTriggeredCounterKind(..)
                | CounterEffect::PutTriggeredCounters(..)
                | CounterEffect::AddCountersBy { .. }
                | CounterEffect::AddCountersUpTo { .. }
                | CounterEffect::EntersWithAdditional { .. },
            )
            | Effect::AddCounters { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::Monstrosity(..)
            | Effect::Adapt(..) => self.counter_clauses(effect),
            Effect::PermitCast { .. }
            | Effect::PermitCastFreeFor { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
            | Effect::GainGraveyardCast { .. } => self.casting_clauses(effect),
            Effect::MayPayAnyCounters { player, kind } => self.pay_any_counters(player, kind),
            Effect::MayPayAnyLife { player } => self.pay_any_life(player),
            Effect::MayPayUpTo { player, cost, most } => self.pay_up_to(player, cost, most),
            Effect::MayPayAnyTimes { player, cost } => self.pay_any_times(player, cost.mana),
            Effect::MayPay { player, cost } => self.offered_payment(player, cost),
            Effect::MayPayBoundedX { player, cost, .. } => {
                self.offered_payment(player, crate::Cost::mana(cost))
            }
            Effect::Counters(
                CounterEffect::RemoveCounters { .. } | CounterEffect::RemovePlayerCounters { .. },
            ) => self.remove_counters(effect),
            Effect::Mana(gain) => self.mana_clauses(gain),
            Effect::UntapUpTo {
                player,
                count,
                permanents,
            } => self.untap_up_to(player, count, permanents),
            Effect::DealDamage { to, amount } => self.damage_this_way(to, amount),
            Effect::Damage(DamageInstruction::DealDamageToEach { to, amount }) => {
                vec![self.damage_to_each(to, amount)]
            }
            Effect::Damage(DamageInstruction::DealDamageExcess { to, amount }) => {
                self.deal_excess_damage(to, amount)
            }
            Effect::Damage(DamageInstruction::DealDamageToPlayerOrPlaneswalker {
                player,
                amount,
            }) => {
                let mut clauses =
                    self.deal_damage(crate::effect::Recipients::Players(player), amount);
                if let Some(last) = clauses.last_mut() {
                    last.push_str(" or a planeswalker that player controls");
                }
                clauses
            }
            Effect::Damage(DamageInstruction::DealDamageUnpreventable { to, amount }) => {
                self.deal_unpreventable_damage(to, amount)
            }
            Effect::Damage(DamageInstruction::DealDamageUnstoppable { to, amount }) => {
                self.deal_unstoppable_damage(to, amount)
            }
            Effect::Damage(DamageInstruction::PreventDamage {
                to,
                prevention,
                from,
                side,
                combat_only,
                then,
            }) => {
                let prevented = self.prevented_before(to, prevention, from, side, combat_only);
                let mut clauses = vec![prevented];
                clauses.extend(self.after_preventing(prevention, then));
                clauses
            }
            // Copies.
            Effect::CreateCopies {
                player,
                of,
                count,
                except,
                arrival,
            } => self.create_copies(player, of, count, except, *arrival),
            Effect::BecomeCopy {
                objects,
                of,
                except,
                duration,
            } => self
                .others_become_copies(objects, of, except, duration)
                .unwrap_or_else(|| vec![self.become_copy(objects, of, except, duration)]),
            // Continuous effects, permissions and rule changes.
            Effect::ModifyByChoice(by) => self
                .gains_chosen_landwalk(&by)
                .unwrap_or_else(|| vec![self.modify_by_choice(&by)]),
            Effect::Modify {
                objects,
                modifications,
                duration,
            } => self.modified(objects, modifications, duration),
            Effect::ChangeText {
                objects,
                words,
                duration,
            } => vec![format!(
                "change the text of {} by replacing all instances of {}{}",
                self.objects(objects),
                words.phrase(&self.words),
                duration_suffix(duration, &self.this),
            )],
            Effect::ChangeRule { rule, duration } => self.change_rule(rule, duration),
            Effect::ChangeMana { change, duration } => self.change_mana(change, duration),
            Effect::ReplaceDamage {
                matching,
                rewrite,
                duration,
            } => vec![self.lasting_damage(matching, rewrite, duration)],
            Effect::ReplaceNextDraw {
                player,
                instead,
                lasting: Some(duration),
            } => self.each_draw(player, instead, duration),
            Effect::ReplaceNextDraw {
                player, instead, ..
            } => self
                .top_of_the_pile_instead(player, instead)
                .map_or_else(|| self.next_draw(player, instead), |said| vec![said]),
            Effect::ReplaceUntil {
                replacement,
                duration,
            } => self.lasting_replacement(replacement, duration),
            Effect::GrantCardAbility(grant) => self.grant_card_ability(grant),
            // Turns, later events and the game.
            Effect::Delay {
                ability,
                object,
                player,
                ..
            } => self.delay_naming(ability, object, player),
            Effect::GrantTrigger { ability, player } => self.grant_trigger(ability, player),
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                object,
            } => self.reflexive_with(condition, ability, carrying, object),
            Effect::GetEmblem { player, emblem } => self.get_emblem(player, emblem),
            Effect::Turn(TurnEffect::DrawGame) => vec!["the game is a draw".to_owned()],
            Effect::Turn(TurnEffect::WinGame(player)) => {
                vec![self.stated(player, ("win", "wins"), |_| "the game".to_owned())]
            }
            Effect::Turn(TurnEffect::LoseGame(player)) => {
                vec![self.stated(player, ("lose", "loses"), |_| "the game".to_owned())]
            }
            Effect::FirstWilling(who, yes, no) => self.first_willing(who, yes, no),
            Effect::FirstToPay {
                players,
                cost,
                paid,
                unpaid,
            } => self.first_to_pay(players, cost, paid, unpaid),
            Effect::TakeDesignation {
                player,
                designation,
            } => {
                let (verb, words) = super::conditions::taking(designation);
                vec![self.stated(player, verb, |_| words.to_owned())]
            }
            Effect::RingTempts(player) => {
                vec![format!("the Ring tempts {}", self.player(player))]
            }
            Effect::Venture { player } => self.ventures(player, false),
            Effect::VentureIntoUndercity { player } => self.ventures(player, true),
            Effect::Turn(TurnEffect::AdditionalStep(step)) => self.additional_step(step),
            Effect::Turn(TurnEffect::AdditionalStepPhases(step, n)) => {
                self.additional_step_phases(step, *n)
            }
            Effect::Turn(TurnEffect::AdditionalPhases { .. }) => self.added_phases(effect),
            Effect::Turn(TurnEffect::PhasesAfterSecondMain(added)) => {
                super::phases::after_second_main(added)
            }
            Effect::Turn(TurnEffect::EndTurn | TurnEffect::RestartGame { .. }) => {
                self.end_or_restart(effect)
            }
            Effect::Turn(TurnEffect::ReverseTurnOrder) => {
                vec!["reverse the game's turn order".to_owned()]
            }
            // The keyword line says the whole ability; this is its reminder's effect.
            Effect::CumulativeUpkeep => vec![
                format!("put an age counter on {}", self.this),
                "then sacrifice it unless you pay its upkeep cost for each age counter on it"
                    .to_owned(),
            ],
            Effect::Turn(TurnEffect::ExtraTurn(player, ability)) => {
                self.extra_turn(player, ability)
            }
            Effect::Turn(TurnEffect::ControlPlayer(player, span)) => {
                self.control_player(player, span)
            }
            Effect::Turn(TurnEffect::ControlPlayerBy {
                controller, player, ..
            }) => {
                let controller = self.player(controller);
                let player = self.player(player);
                vec![format!(
                    "{controller} controls {player} during their next turn"
                )]
            }
            Effect::Subgame => vec![
                "players play a Magic subgame, using their libraries as their decks".to_owned(),
            ],
        }
    }
}
