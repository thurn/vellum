//! [`Run::instruction`] dispatches each effect; nested ones use [`Run::carry_out`]. They act on
//! on objects in entry order or together through [`at_once`].
//!
//! Implements: CR 608.2f

use vellum_card::{Amount, Arrival, ChoiceEffect, Effect, Objects};
use vellum_kernel::memos::AbilityKey;

use crate::actions::{
    airbend, amass, attach, choose_cards, coins, counter, destroy, dice, discard, discover,
    earthbend, exile, explore, fateseal, manifest_dread, meld, mill, regenerate, sacrifice, scry,
    search, shuffle, surveil, tap, transform,
};
use crate::casting::{payment, start};
use crate::game::{designations, ending, life, restart, subgame};
use crate::interpret::run::{Run, exchanged};
use crate::interpret::{Outcome, bring, choose, fight, may, named, repeat};
use crate::objects::{copy, linked, one_shot, phasing};
use crate::stack::delayed_triggers::{self, reflexive};
use crate::zones::{self, counters, drawing, emblems, library, proliferate, tokens};
use crate::{card::Stop, fixed::Full, keywords::flashback, layout::Layout};
use crate::{combat::damage, continuous, mana, replacement};

impl<L: Layout> Run<'_, '_, L> {
    /// Carries out one instruction, an arm for each entry. A group's outcome is its last one's.
    #[inline]
    #[allow(clippy::too_many_lines)]
    pub(super) fn instruction(&mut self, effect: &'static Effect) -> Result<Outcome<L>, Stop> {
        Ok(match *effect {
            Effect::Sequence(effects) => {
                for effect in effects {
                    self.carry_out(effect)?;
                }
                self.registers.outcome
            }
            // See CR 608.2h: "the answer is determined only once, when the effect is applied."
            Effect::If {
                condition,
                then,
                otherwise,
            } => {
                let branch = if self.scene().try_holds(&condition)? {
                    Some(then)
                } else {
                    otherwise
                };
                self.carry_out_or_nothing(branch)?;
                self.registers.outcome
            }
            // See CR 608.2d: "the player announces these while applying the effect."
            Effect::May { player, effect } => {
                if self.optional_action_taken_already() {
                    Outcome::default()
                } else if let Effect::Discard {
                    player: discarder,
                    count: Amount::Fixed(1),
                } = *effect
                    && let Some(chooser) = self.one(player)
                    && self.in_turn_order(discarder).eq([chooser])
                {
                    crate::coverage::hit(effect);
                    let outcome =
                        self.noting_discards(|run| discard::optional_one(run, chooser))?;
                    self.optional_taken(outcome)?
                } else if let Effect::Sacrifice(Objects::Granter) = *effect
                    && let Some(chooser) = self.one(player)
                {
                    crate::coverage::hit(effect);
                    let outcome = sacrifice::optional_granter(self, chooser)?;
                    self.optional_taken(outcome)?
                } else if let Effect::SacrificeChosen {
                    player: sacrificer,
                    filter,
                    count: Amount::Fixed(1),
                    distinct_types,
                    other,
                } = *effect
                    && distinct_types.is_empty()
                    && let Some(chooser) = self.one(player)
                    && self.in_turn_order(sacrificer).eq([chooser])
                {
                    crate::coverage::hit(effect);
                    let outcome = sacrifice::optional_one(self, chooser, filter, other)?;
                    self.optional_taken(outcome)?
                } else if let Effect::AddManaOfOneColor {
                    player: recipient,
                    amount,
                    terms,
                } = *effect
                    && let Some(chooser) = self.one(player)
                    && self.in_turn_order(recipient).eq([chooser])
                {
                    crate::coverage::hit(effect);
                    let outcome =
                        mana::add_of_one_color_instruction(self, recipient, amount, terms, true)?;
                    self.optional_taken(outcome)?
                } else {
                    may::instruction(self, player, effect)?;
                    self.registers.outcome
                }
            }
            Effect::Unless { .. } | Effect::UnlessAny { .. } => {
                payment::unless(self, effect)?;
                self.registers.outcome
            }
            Effect::EachMayPay {
                players,
                cost,
                then_unpaid,
            } => {
                payment::each_may_pay(self, players, cost, then_unpaid)?;
                self.registers.outcome
            }
            Effect::CumulativeUpkeep => {
                crate::keywords::cumulative_upkeep::instruction(self)?;
                self.registers.outcome
            }
            Effect::OnStack(vellum_card::StackEffect::Ward) => {
                crate::keywords::ward::instruction(self)?;
                self.registers.outcome
            }
            Effect::OnStack(vellum_card::StackEffect::ChangeTargets { of, how }) => {
                crate::stack::retarget::instruction(self, of, how)?;
                self.registers.outcome
            }
            Effect::OnStack(vellum_card::StackEffect::GainControl { of }) => {
                crate::stack::control::instruction(self, of)?;
                self.registers.outcome
            }
            Effect::OnStack(other) => {
                crate::stack::of_a_spell(self, other)?.unwrap_or(self.registers.outcome)
            }
            Effect::ForEachPlayer {
                players,
                starting_with_you,
                effect,
            } => {
                self.for_each_player(players, starting_with_you, effect)?;
                self.registers.outcome
            }
            Effect::ForEachObject { objects, effect } => {
                self.for_each_object(objects, effect)?;
                self.registers.outcome
            }
            Effect::WithSavedCount(count, body) => self.with_saved_count(count, body)?,
            Effect::ForEachColor(body) => crate::interpret::each_color::instruction(self, body)?,
            Effect::OneOf(effects) => {
                crate::interpret::one_of::instruction(self, effects)?;
                self.registers.outcome
            }
            Effect::Repeat { player, body, stop } => {
                repeat::instruction(self, player, body, stop)?;
                self.registers.outcome
            }
            Effect::RestartGame { filter } => {
                restart::instruction(self, filter)?;
                self.registers.outcome
            }
            Effect::EndTurn => {
                let (game, resolving) = self.resolving();
                crate::turn::end_the_turn(game, resolving)?;
                return Err(Stop::EndTurn);
            }
            Effect::Choose {
                player,
                among,
                prompt,
                optional,
                hidden,
            } => choose::instruction(self, player, among, prompt, (optional, hidden))?,
            Effect::ChooseCards {
                player,
                among,
                count,
                limit,
                prompt,
            } => choose_cards::cards_instruction(self, player, among, count, (limit, prompt))?,
            Effect::ChooseAtRandom(among) => choose::at_random_instruction(self, among)?,
            Effect::ChooseRandomUpTo { among, count } => choose::randoms(self, among, count)?,
            Effect::ChooseFor(card) => choose::remember_instruction(self, card)?,
            Effect::LookAt { player, cards } => zones::look_at_instruction(self, player, cards),
            Effect::ChooseValue {
                player,
                kind,
                among,
            } => named::instruction(self, player, kind, among)?,
            Effect::Choice(choice) => super::choices::instruction(self, choice)?,
            Effect::Counter(objects) => counter::instruction(self, objects)?,
            Effect::CounterInto { spells, zone } => counter::into_instruction(self, spells, zone)?,
            Effect::CopySpell {
                spells,
                count,
                except,
                new_targets,
                controller,
            } => copy::instruction(self, spells, count, except, new_targets, controller)?,
            Effect::Destroy {
                objects,
                regeneration,
            } => destroy::instruction(self, objects, regeneration)?,
            Effect::Regenerate(objects) => regenerate::instruction(self, objects)?,
            Effect::Tap(objects) => crate::actions::tap::instruction(self, objects)?,
            Effect::Untap(objects) => tap::untap_instruction(self, objects)?,
            Effect::SkipNextUntap(objects) => tap::skip_next_untap_instruction(self, objects)?,
            Effect::EquipPlaneswalker(to) => attach::equip_planeswalker(self, to)?,
            Effect::Unattach(objects) => attach::unattach_instruction(self, objects)?,
            Effect::ExiledInstead { objects, of } => {
                crate::interpret::instead::instruction(self, objects, of)?
            }
            Effect::PhaseOut(objects) => phasing::instruction(self, objects)?,
            Effect::PhaseOutUntilThisLeaves(o) => phasing::until_this_leaves_instruction(self, o)?,
            Effect::Goad(objects) => crate::actions::goad::instruction(self, objects)?,
            Effect::SetPrepared { objects, prepared } => {
                crate::objects::preparation::instruction(self, objects, prepared)?
            }
            Effect::PreventDamage {
                to,
                prevention,
                from,
                side,
                combat_only,
                then,
            } => {
                let from = (from, then);
                damage::shields::prevent_instruction(self, to, prevention, from, side, combat_only)?
            }
            Effect::Attach { objects, to } => attach::instruction(self, objects, to)?,
            Effect::ReattachAura { aura } => attach::reattach(self, aura)?,
            Effect::Exile(objects) => exile::instruction(self, objects)?,
            Effect::ExileUntil {
                player,
                matching,
                when_found,
            } => exile::until_instruction(self, player, matching, when_found)?,
            Effect::ExileUntilThisLeaves(objects) => {
                one_shot::exile_until_this_leaves_instruction(self, objects)?
            }
            Effect::ExileLinked(cards) => linked::exile_instruction(self, cards)?,
            Effect::Sacrifice(objects) => sacrifice::instruction(self, objects)?,
            Effect::SacrificeChosen {
                player,
                filter,
                count,
                distinct_types,
                other,
            } => sacrifice::chosen_instruction(self, player, filter, count, distinct_types, other)?,
            keep @ (Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepUpToSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::KeepByTypeDestroyRest { .. }) => sacrifice::keep(self, keep)?,
            Effect::ReturnToHand(objects) => zones::return_to_hand_instruction(self, objects)?,
            Effect::PutIntoGraveyard(objects) => {
                zones::put_into_graveyard_instruction(self, objects)?
            }
            Effect::ReturnToBattlefield(cards) => zones::return_instruction(self, cards)?,
            Effect::PutOntoBattlefield(onto) => zones::put_onto_instruction(self, onto, None)?,
            Effect::PutOntoAttached { put, host } => {
                zones::put_onto_instruction(self, put, Some(host))?
            }
            Effect::Reveal(cards) => crate::actions::reveal::instruction(self, cards)?,
            Effect::RevealUntil {
                player,
                filter,
                then,
            } => crate::actions::reveal::until_instruction(self, player, filter, then, None)?,
            Effect::RevealUntilCounted {
                player,
                filter,
                count,
                then,
            } => crate::actions::reveal::until_instruction(
                self,
                player,
                filter,
                Some(then),
                Some(count),
            )?,
            Effect::Transform(objects) => transform::instruction(self, objects)?,
            Effect::Meld(partner) => meld::instruction(self, partner, false)?,
            Effect::MeldAttacking(partner) => meld::instruction(self, partner, true)?,
            Effect::Flip(objects) => crate::actions::flip::instruction(self, objects)?,
            Effect::TurnFaceUp(objects) => {
                crate::objects::face_down::turn_up_instruction(self, objects)?
            }
            Effect::TurnFaceDown(objects) => crate::objects::turn_down::instruction(self, objects)?,
            Effect::Doors { rooms, how } => crate::objects::room::instruction(self, rooms, how)?,
            Effect::ReturnTransformed {
                cards,
                tapped,
                under,
                counters,
            } => transform::return_instruction(self, cards, tapped, under, counters)?,
            Effect::ReturnTransformedAttached(how) => transform::attached::instruction(self, how)?,
            Effect::PutIntoLibrary { objects, position } => {
                library::put_instruction(self, objects, position)?
            }
            Effect::PutBack { player, count } => {
                library::put_back_instruction(self, player, count)?
            }
            Effect::ExchangeZones(exchange) => exchanged::instruction(self, exchange)?,
            Effect::PutAnyOnBottom { player } => {
                library::put_any_on_bottom_instruction(self, player)?
            }
            Effect::Shuffle { player } => shuffle::instruction(self, player)?,
            Effect::ShuffleInto { player, cards } => {
                shuffle::into_instruction(self, player, cards)?
            }
            Effect::ShuffleTogether { players, cards } => {
                shuffle::together_instruction(self, players, cards)?
            }
            Effect::Dig {
                player,
                library,
                look,
                take,
                top,
                top_optional,
                rest,
            } => library::dig_instruction(
                self,
                player,
                library,
                look,
                take,
                top,
                top_optional,
                rest,
            )?,
            Effect::Fateseal {
                player,
                library,
                count,
            } => fateseal::instruction(self, player, library, count)?,
            Effect::Search {
                player,
                filter,
                count,
                found,
            } => search::instruction(self, player, filter, count, found)?,
            Effect::SearchZones {
                searcher,
                owner,
                zones,
                filter,
                count,
                found,
                either,
            } => search::zones_instruction(
                self, searcher, *owner, zones, filter, count, found, either,
            )?,
            Effect::Wish { filter } => zones::outside::wish(self, filter)?,
            Effect::Draw { player, count } => drawing::instruction(self, player, count)?,
            Effect::Discard { player, count } => discard::instruction(self, player, count)?,
            Effect::DiscardCards(cards) => discard::named_instruction(self, cards)?,
            Effect::DiscardUpTo { player, count } => {
                discard::up_to_instruction(self, player, count)?
            }
            Effect::DiscardAtRandom { player, count } => {
                discard::at_random_instruction(self, player, count)?
            }
            Effect::Mill { player, count } => mill::instruction(self, player, count)?,
            Effect::Scry { player, count } => scry::instruction(self, player, count)?,
            Effect::Surveil { player, count } => surveil::instruction(self, player, count)?,
            Effect::Explore(objects) => explore::instruction(self, objects)?,
            Effect::Discover {
                player,
                value,
                then,
            } => discover::instruction(self, player, value, then)?,
            Effect::Keyword(keyword) => crate::interpret::keyword::keyword(self, keyword)?,
            Effect::Mutate(objects) => crate::objects::mutate::instruction(self, objects)?,
            Effect::ManifestDread(players) => manifest_dread::instruction(self, players)?,
            Effect::Manifest(m) => crate::actions::manifest::instruction(self, m)?,
            Effect::Amass {
                player,
                army,
                count,
            } => amass::instruction(self, player, army, count)?,
            Effect::Airbend(objects) => airbend::instruction(self, objects)?,
            Effect::Earthbend { target, count } => earthbend::instruction(self, target, count)?,
            Effect::Subgame => subgame::instruction(self)?,
            Effect::FlipCoin(players) => coins::instruction(self, players)?,
            Effect::Throw(throw) => crate::actions::throw::instruction(self, throw)?,
            Effect::RollDie(roll) => dice::instruction(self, roll)?,
            Effect::RollAgain => self.roll_again(),
            Effect::DealDamageUnpreventable { to, amount } => {
                damage::split::unpreventable(self, to, amount)?
            }
            Effect::DealDamageExcess { to, amount } => {
                damage::split::excess_to_controller(self, Objects::This, to, amount)?
            }
            Effect::DealDamageFromExcess { from, to, amount } => {
                damage::split::excess_to_controller(self, from, *to, amount)?
            }
            Effect::GainLife { player, amount } => life::gain_instruction(self, player, amount)?,
            Effect::LoseLife { player, amount } => life::lose_instruction(self, player, amount)?,
            Effect::LoseLifeUnlessEach {
                players,
                times,
                life,
                cost,
            } => {
                payment::lose_life_unless_each(self, players, times, life, cost)?;
                self.registers.outcome
            }
            Effect::SetLife { player, to } => life::set_instruction(self, player, to)?,
            Effect::CreateTokens {
                player,
                token,
                count,
                arrival,
            } => tokens::create_instruction(self, player, token, count, arrival)?,
            Effect::CreateTokensTogether(by, kinds) => tokens::create_group(self, by, kinds)?,
            Effect::CreateSizedTokens(sized) => {
                tokens::create_sized_instruction(self, sized, Arrival::NONE)?
            }
            Effect::Bring(bring) => bring::instruction(self, bring)?,
            Effect::CreateTokensWithCounters(made) => tokens::create_countered(self, made)?,
            Effect::CreateTokensBlocking(made) => zones::blocking::create(self, &made)?,
            Effect::CreateCopies {
                player,
                of,
                count,
                except,
                arrival,
            } => tokens::create_copies_instruction(self, player, of, count, except, *arrival)?,
            Effect::BecomeCopy {
                objects,
                of,
                except,
                duration,
            } => continuous::become_copy_instruction(self, objects, of, except, duration)?,
            Effect::AddRandomMissingCounter { objects, kinds } => {
                counters::random::instruction(self, objects, kinds)?
            }
            Effect::AddCounterOfChoice { objects, kinds } => {
                counters::any::add_of_choice_instruction(self, objects, kinds)?
            }
            Effect::AddCounters {
                objects,
                kind,
                count,
            } => counters::add_instruction(self, objects, kind, count)?,
            Effect::AddCountersToBoth {
                first,
                second,
                kind,
                count,
            } => counters::add_to_both(self, first, second, kind, count)?,
            Effect::AddCounterKinds { objects, kinds } => {
                counters::put_kinds(self, objects, kinds)?
            }
            Effect::DistributeCounters {
                objects,
                kind,
                count,
            } => counters::distribute::instruction(self, objects, kind, count)?,
            Effect::DistributeCountersBy { .. } => counters::distribute::counted(self, effect)?,
            Effect::AddPlayerCounters {
                player,
                kind,
                count,
            } => counters::add_player_instruction(self, player, kind, count)?,
            Effect::Proliferate => proliferate::instruction(self)?,
            Effect::MayPayAnyCounters { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPay { .. }
            | Effect::MayCast { .. }
            | Effect::MayCastUpTo { .. }
                if self.optional_action_taken_already() =>
            {
                Outcome::default()
            }
            Effect::MayPayAnyCounters { player, kind } => {
                let outcome = payment::may_pay_any_counters(self, player, kind)?;
                self.optional_taken(outcome)?
            }
            Effect::MayPayAnyLife { player } => {
                let outcome = payment::may_pay_any_life(self, player)?;
                self.optional_taken(outcome)?
            }
            Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. } => {
                let outcome = payment::may_pay_repeated(self, *effect)?;
                self.optional_taken(outcome)?
            }
            Effect::MayPay { player, cost } => {
                let outcome = payment::may_pay_instruction(self, player, cost)?;
                self.optional_taken(outcome)?
            }
            Effect::RemoveCounters {
                objects,
                kind,
                count,
                up_to,
            } => counters::remove_instruction(self, objects, kind, count, up_to)?,
            Effect::RemovePlayerCounters {
                player,
                kind,
                count,
                up_to,
            } => counters::any::remove_player_instruction(self, player, kind, count, up_to)?,
            Effect::RemoveAllCounters(objects) => counters::remove_all_instruction(self, objects)?,
            Effect::RemoveAllCountersFrom(from) => counters::any::remove_all_from(self, from)?,
            Effect::DoubleCounters { objects, kind } => counters::double(self, objects, kind)?,
            Effect::MoveCounter { kind, from, to } => counters::move_one(self, kind, from, to)?,
            Effect::MoveOneOfEachMissingCounter { from, to } => {
                counters::moved::one_of_each_missing(self, from, to)?
            }
            Effect::MoveSomeCounters { from, to } => counters::moved::some(self, from, to)?,
            Effect::PutCountersOf { from, to } => counters::put_all_of(self, from, to)?,
            Effect::PutOneOfEachTriggeredCounterKind(to) => {
                counters::put_triggered_kinds(self, to)?
            }
            Effect::AddCountersUpTo {
                objects,
                kind,
                most,
            } => counters::up_to::instruction(self, objects, kind, most)?,
            Effect::EntersWithAdditional {
                spells,
                kind,
                count,
            } => replacement::enters_with_additional(self, spells, kind, count)?,
            Effect::Monstrosity(count) => crate::actions::monstrosity::instruction(self, count)?,
            Effect::Adapt(n) => crate::actions::adapt::instruction(self, n)?,
            Effect::MarkAbilityUsed => self.mark_ability_used()?,
            Effect::ItBecomes(time) => crate::turn::day_night::instruction(self, time)?,
            Effect::ChangeSpeed { player, by } => crate::game::speed::instruction(self, player, by),
            Effect::AddMana { player, mana } => mana::add_instruction(self, player, mana)?,
            Effect::AddProduct { player } => mana::add_product_instruction(self, player)?,
            Effect::AddManaOfKind {
                player,
                kind,
                amount,
                spent_only,
            } => mana::add_of_kind_instruction(self, player, kind, amount, spent_only)?,
            Effect::AddManaOfOneColor {
                player,
                amount,
                terms,
            } => mana::add_of_one_color_instruction(self, player, amount, terms, false)?,
            Effect::AddManaTwoColors(mana) => mana::add_two_colors_instruction(self, *mana)?,
            Effect::AddManaKept {
                player,
                color,
                amount,
                until,
            } => mana::add_kept_instruction(self, player, color, amount, until)?,
            // The definition check holds it to the end of the turn.
            Effect::AddManaKeptRestricted {
                player,
                color,
                amount,
                until: _,
                spent_only,
            } => mana::add_kept_restricted_instruction(self, player, color, amount, spent_only)?,
            Effect::AddManaInAnyCombination { .. }
            | Effect::AddRestrictedManaInAnyCombination { .. } => {
                mana::add_combination_instruction(self, *effect)?
            }
            Effect::AddManaInAnyCombinationOf(mana) => mana::add_in_colors_of(self, mana)?,
            Effect::AddManaKeptInColors(mana) => mana::add_kept_in_colors(self, mana)?,
            Effect::Modify {
                objects,
                modifications,
                duration,
            } => continuous::instruction(self, objects, modifications, duration)?,
            Effect::ModifyByChoice(by) => continuous::by_choice_instruction(self, by)?,
            Effect::ChangeText {
                objects,
                words,
                duration,
            } => crate::continuous::text::instruction(self, objects, words, duration)?,
            Effect::ExchangeControl(first, second) => {
                continuous::exchange_instruction(self, first, second)?
            }
            Effect::NoteLifeTotal(player) => life::note_instruction(self, player)?,
            Effect::ExchangeLife { .. } | Effect::ExchangeLifeBetween(_) => {
                life::exchange_instruction(self, effect)?
            }
            Effect::ExchangeLifeAndPower { .. } | Effect::ExchangeLifeAndToughness { .. } => {
                life::exchange_stat_instruction(self, effect)?
            }
            Effect::DealDamage { .. }
            | Effect::DealDamageToPlayerOrPlaneswalker { .. }
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. } => self.damage_in_one_window(effect)?,
            Effect::DealDamageFrom { .. } | Effect::DealDamageToThemselves(_) => {
                let lost = self.sum_life_lost();
                counters::at_once::begin(self.game.table, self.game.sink);
                let dealt = fight::deal(self, effect);
                let dealt = counters::at_once::finish(self.game(), dealt)?;
                self.match_life_lost(lost)?;
                dealt
            }
            Effect::Fight(..) | Effect::MutualDamage { .. } => {
                let lost = self.sum_life_lost();
                let dealt = fight::instruction(self, effect)?;
                self.match_life_lost(lost)?;
                dealt
            }
            Effect::ChangeRule { rule, duration } => {
                continuous::change_rule_instruction(self, rule, duration)?
            }
            Effect::ChangeMana { change, duration } => {
                continuous::change_mana_instruction(self, change, duration)?
            }
            Effect::ReplaceNextDraw { .. } => replacement::next_instruction(self, effect)?,
            Effect::ReplaceUntil {
                replacement,
                duration,
            } => replacement::lasting::instruction(self, replacement, duration)?,
            Effect::ReplaceDamage {
                matching,
                rewrite,
                duration,
            } => replacement::damage::lasting::instruction(self, matching, rewrite, duration)?,
            Effect::ControlPlayer(players, span) => {
                continuous::turns::control_player_instruction(self, players, span)?
            }
            Effect::AdditionalStep(step) => crate::turn::additional_step(self.game(), step)?,
            Effect::AdditionalStepPhases(step, amount) => {
                let count = self.scene().amount(*amount)?;
                let player = self.resolution().entry.controller();
                crate::turn::additional_step_phases(self.game(), player, step, count)?
            }
            Effect::AdditionalPhases {
                after,
                phases,
                only,
            } => {
                let entry = &self.resolution().entry;
                let by = (entry.card(), entry.controller());
                crate::turn::additional_phases(self.game(), by, after, phases, only)?
            }
            Effect::PhasesAfterSecondMain(phases) => {
                crate::turn::second_main::phases_after(self.game(), phases)?
            }
            Effect::ExtraTurn(players, ability) => {
                continuous::turns::extra_turn_instruction(self, players, ability)?
            }
            Effect::GainGraveyardCast { objects, keyword } => {
                flashback::instruction(self, objects, keyword)?
            }
            Effect::GrantCardAbility(grant) => {
                crate::continuous::grants::card_ability_instruction(self, grant)?
            }
            Effect::PermitCast {
                player,
                cards,
                duration,
                terms,
            } => start::permit_instruction(self, player, cards, duration, terms, false)?,
            Effect::PermitCastFreeFor {
                player,
                cards,
                duration,
                terms,
                free_for: _,
            } => start::permit_instruction(self, player, cards, duration, *terms, true)?,
            Effect::MayCast {
                player,
                card,
                terms,
                free_below,
                copy,
                face,
                within_x,
                any_number,
                instead,
            } => {
                let outcome = start::may_cast_instruction(
                    self, player, card, *terms, free_below, copy, face, within_x, any_number,
                    instead,
                )?;
                self.optional_taken(outcome)?
            }
            Effect::MayCastUpTo { .. } => start::may_cast_up_to(self, effect)?,
            Effect::UntapUpTo {
                player,
                count,
                permanents,
            } => tap::untap_up_to_instruction(self, player, count, permanents)?,
            Effect::Delay {
                ability,
                carrying,
                object,
            } => delayed_triggers::instruction(self, ability, carrying, object)?,
            Effect::GrantTrigger { ability, player } => {
                delayed_triggers::grant(self, ability, player)?
            }
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                object,
            } => reflexive(self, condition, ability, carrying, object)?,
            Effect::GetEmblem { player, emblem } => emblems::instruction(self, player, emblem)?,
            Effect::FirstWilling(who, yes, no) => may::first_willing(self, who, yes, no)?,
            Effect::WinGame(players) => ending::win_instruction(self, players)?,
            Effect::LoseGame(players) => ending::lose_instruction(self, players)?,
            Effect::TakeDesignation {
                player,
                designation,
            } => designations::instruction(self, player, designation)?,
            Effect::RingTempts(players) => crate::actions::ring::instruction(self, players)?,
            Effect::Venture { player } => {
                crate::game::dungeon::venture_instruction(self, player, None)?
            }
            Effect::VentureIntoUndercity { player } => crate::game::dungeon::venture_instruction(
                self,
                player,
                Some(vellum_card::Subtype::Undercity),
            )?,
        })
    }
    /// An optional action's or cost's outcome, recorded if taken ([`Run::took_optional_action`]).
    #[inline]
    pub(crate) fn optional_taken(&mut self, outcome: Outcome<L>) -> Result<Outcome<L>, Full> {
        if outcome.did {
            self.took_optional_action()?;
        }
        Ok(outcome)
    }
    /// A declined action and an instruction adding zero mana have an empty outcome.
    #[cold]
    #[inline(never)]
    fn mark_ability_used(&mut self) -> Result<Outcome<L>, Full> {
        let scene = self.scene();
        let outcome = scene.registers.outcome;
        if outcome.did
            && let Some(source) = scene.source()
            && let Some(ability) = self.resolution().entry.ability()
            && !self
                .state()
                .ability_used_this_turn(source.slot, AbilityKey::numbered(ability.number()))
        {
            self.game()
                .state
                .mark_ability_used(source.slot, AbilityKey::numbered(ability.number()))?;
        }
        Ok(outcome)
    }
}

/// Whether what `effect` does to every player and object it names is one event of the
/// rules ([CR 608.2f](https://yawgatog.com/resources/magic-rules/#R6082f)): "Some spells and
/// abilities include actions taken on multiple players and/or objects. In most cases, each such
/// action is processed simultaneously. If the action can't be processed simultaneously, it's
/// instead processed considering each affected player or object individually."
///
/// Searches, shuffles and casting a spell take separate steps, but a move of several cards can be
/// one event (`event::move_batch`). See [CR 121.2](https://yawgatog.com/resources/magic-rules/#R1212):
/// "Cards may only be drawn one at a time." A recording sink or a tap or excess trigger reads this.
#[cold]
pub(super) fn at_once(effect: &Effect) -> bool {
    if let Effect::Bring(bring) = effect {
        return bring.acts_at_once();
    }
    matches!(
        effect,
        Effect::Destroy { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::PhaseOutUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepUpToSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::KeepByTypeDestroyRest { .. }
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::Choice(ChoiceEffect::ReturnEitherFace(_))
            | Effect::PutOntoBattlefield(_)
            | Effect::PutOntoAttached { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::Shuffle { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::DealDamage { .. }
            | Effect::DealDamageExcess { .. }
            | Effect::DealDamageUnpreventable { .. }
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::DealDamageToPlayerOrPlaneswalker { .. }
            | Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::DealDamageToThemselves(_)
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::LoseLifeUnlessEach { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateSizedTokens(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::CreateCopies { .. }
            | Effect::AddCounters { .. }
            | Effect::AddPlayerCounters { .. }
            | Effect::DistributeCounters { .. }
            | Effect::DistributeCountersBy { .. }
            | Effect::MayPayAnyCounters { .. }
            | Effect::MayPayUpTo { .. }
            | Effect::MayPayAnyTimes { .. }
            | Effect::MayPayBoundedX { .. }
            | Effect::MayPay { .. }
            | Effect::RemoveCounters { .. }
            | Effect::RemovePlayerCounters { .. }
            | Effect::RemoveAllCounters(_)
            | Effect::RemoveAllCountersFrom(_)
            | Effect::DoubleCounters { .. }
            | Effect::MoveCounter { .. }
            | Effect::MoveOneOfEachMissingCounter { .. }
            | Effect::MoveSomeCounters { .. }
            | Effect::PutCountersOf { .. }
            | Effect::AddCountersToBoth { .. }
            | Effect::AddCounterKinds { .. }
            | Effect::AddRandomMissingCounter { .. }
            | Effect::PutOneOfEachTriggeredCounterKind(_)
            | Effect::AddCountersUpTo { .. }
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::ChangeSpeed { .. }
            | Effect::AddMana { .. }
            | Effect::AddManaOfKind { .. }
            | Effect::AddManaKept { .. }
            | Effect::AddManaKeptRestricted { .. }
            | Effect::AddManaInAnyCombination { .. }
            | Effect::AddRestrictedManaInAnyCombination { .. }
            | Effect::AddManaInAnyCombinationOf(_)
            | Effect::AddManaKeptInColors(_)
            | Effect::AddManaOfOneColor { .. }
            | Effect::AddManaTwoColors(_)
            | Effect::AddProduct { .. }
            | Effect::Untap(_)
            | Effect::UntapUpTo { .. }
            | Effect::WinGame(_)
            | Effect::LoseGame(_)
            | Effect::RollAgain
    )
}
