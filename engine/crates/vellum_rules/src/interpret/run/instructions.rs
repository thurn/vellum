//! [`Run::instruction`] dispatches each effect; nested ones use [`Run::carry_out`]. They act on
//! on objects in entry order or together through [`at_once`].
//!
//! Implements: none. Dispatches each effect instruction to its module.

use vellum_card::ManaGain;
use vellum_card::{Amount, Arrival, Effect, Objects};
use vellum_kernel::memos::AbilityKey;

use crate::actions::{
    airbend, amass, assimilate, attach, choose_cards, coins, counter, destroy, dice, discard,
    discover, earthbend, exile, explore, fateseal, manifest_dread, meld, mill, regenerate,
    sacrifice, scry, search, shuffle, surveil, tap, transform,
};
use crate::casting::{payment, start};
use crate::combat::damage;
use crate::game::{designations, ending, life, linked_life, restart, subgame};
use crate::interpret::{
    Outcome, bring, choose, fight, may, named, repeat,
    run::{Run, exchanged},
};
use crate::objects::{copy, linked, one_shot, phasing};
use crate::stack::delayed_triggers::{self, reflexive};
use crate::zones::{self, counters, drawing, emblems, library, proliferate, tokens};
use crate::{
    card::Stop, continuous, fixed::Full, keywords::flashback, layout::Layout, mana, replacement,
    state::Zone,
};

impl<L: Layout> Run<'_, '_, L> {
    /// The definition whose spell or ability this is.
    pub(crate) fn ability_card(&self) -> L::Card {
        self.subject.of.card
    }

    /// Carries out one instruction, an arm for each entry. A group's outcome is its last one's.
    #[inline]
    #[allow(clippy::too_many_lines)]
    pub(super) fn instruction(&mut self, effect: &'static Effect) -> Result<Outcome<L>, Stop> {
        Ok(match *effect {
            Effect::Sequence(effects) => {
                for (at, effect) in effects.iter().enumerate() {
                    if discard::pays_for_next(effect, effects.get(at + 1)) {
                        let hands = self.state().in_zone(Zone::Hand);
                        discard::run_as_cost(self, hands, |run| run.carry_out(effect))?;
                    } else {
                        self.carry_out(effect)?;
                    }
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
            Effect::OwnersPut(effect) => self.by_owners(effect)?,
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
                } else if let Effect::Mana(ManaGain::OfOneColor {
                    player: recipient,
                    amount,
                    terms,
                }) = *effect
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
            Effect::ForEachTarget { spec, effect } => {
                self.for_each_target(spec, effect)?;
                self.registers.outcome
            }
            Effect::ForEachObject { objects, effect } => {
                self.for_each_object(objects, effect)?;
                self.registers.outcome
            }
            Effect::WithSavedCount(count, body) => self.with_saved_count(count, body)?,
            Effect::ForEachColor(body) => crate::interpret::each_color::instruction(self, body)?,
            Effect::OneOf(effects) => {
                crate::interpret::one_of::by(self, vellum_card::Players::You, effects, false)?;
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
            } => {
                if optional && self.optional_action_taken_already() {
                    Outcome::default()
                } else {
                    let outcome =
                        choose::instruction(self, player, among, prompt, (optional, hidden))?;
                    if optional {
                        self.optional_taken(outcome)?
                    } else {
                        outcome
                    }
                }
            }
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
            Effect::Regenerate(objects) => regenerate::instruction(self, objects, None)?,
            Effect::RegenerateThen { objects, then } => {
                regenerate::instruction(self, objects, Some(then))?
            }
            Effect::RemoveAllDamage(objects) => regenerate::remove_all_damage(self, objects),
            Effect::Tap(objects) => crate::actions::tap::instruction(self, objects)?,
            Effect::Untap(objects) => tap::untap_instruction(self, objects)?,
            Effect::SkipNextUntap(objects) => tap::skip_next_untap_instruction(self, objects)?,
            Effect::EquipPlaneswalker(to) => attach::equip_planeswalker(self, to)?,
            Effect::Unattach(objects) => attach::unattach_instruction(self, objects)?,
            Effect::ExiledInstead { objects, of } => {
                crate::interpret::instead::instruction(self, objects, of)?
            }
            Effect::PhaseOut(objects) => phasing::instruction(self, objects)?,
            Effect::PhaseOutUntilThisLeaves { objects, tapped } => {
                phasing::until_this_leaves_instruction(self, objects, tapped)?
            }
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
            Effect::AttachToPlayer { aura, player } => attach::to_player(self, aura, player)?,
            Effect::ReattachAura { aura } => attach::reattach(self, aura)?,
            Effect::ReattachEachToChosenOpponent(auras) => {
                attach::each_to_opponent::instruction(self, auras)?
            }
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
            keep @ Effect::Keep(_) => sacrifice::keep(self, keep)?,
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
            } => crate::actions::reveal::until_instruction(self, player, filter, then, None, None)?,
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
                None,
            )?,
            Effect::Transform(objects) => transform::instruction(self, objects)?,
            Effect::Meld(partner) => meld::instruction(self, partner, false)?,
            Effect::MeldAttacking(partner) => meld::instruction(self, partner, true)?,
            Effect::Flip(objects) => crate::actions::flip::instruction(self, objects)?,
            Effect::BecomeBlocked(objects) => {
                crate::combat::undeclared::become_blocked_instruction(self, objects)?
            }
            Effect::ReturnFlipped(objects) => {
                crate::actions::flip::return_instruction(self, objects)?
            }
            Effect::ReturnWithLandsTapped(objects) => {
                zones::return_with_lands_tapped_instruction(self, objects)?
            }
            Effect::TurnFaceUp(objects) => {
                crate::objects::face_down::turn_up_instruction(self, objects)?
            }
            Effect::TurnFaceDown(objects) => {
                crate::objects::turn_down::instruction(self, objects, vellum_card::FaceIx::DOWN)?
            }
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
            Effect::DrawUpTo { player, max } => drawing::up_to_instruction(self, player, max)?,
            Effect::Discard { player, count } => discard::instruction(self, player, count)?,
            Effect::DiscardCards(cards) => discard::named_instruction(self, cards)?,
            Effect::DiscardUpTo { player, count } => {
                discard::up_to_instruction(self, player, count)?
            }
            Effect::DiscardAnyNumberAtRandom { player } => {
                discard::any_number_at_random_instruction(self, player)?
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
            Effect::Assimilate(objects) => assimilate::instruction(self, objects)?,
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
            Effect::CreateTokensOfEach {
                player,
                tokens,
                count,
            } => tokens::create_of_each(self, player, tokens, count)?,
            Effect::CreateSizedTokens(sized) => {
                tokens::create_sized_instruction(self, sized, Arrival::NONE)?
            }
            Effect::Bring(bring) => bring::instruction(self, bring)?,
            Effect::CreateTokensWithCounters(made) => tokens::create_countered(self, made)?,
            Effect::CreateTokensBlocking(made) => zones::blocking::create(self, &made)?,
            Effect::CreateTokensAttachedToPlayer {
                controller,
                token,
                amount,
                attached_to,
            } => tokens::create_attached_to_player(self, controller, token, amount, attached_to)?,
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
            Effect::DoublePlayerCounters { player, kind } => {
                counters::double::double_player(self, player, kind)?
            }
            Effect::MoveCounter { kind, from, to } => counters::move_one(self, kind, from, to)?,
            Effect::MoveOneOfEachMissingCounter { from, to } => {
                counters::moved::one_of_each_missing(self, from, to)?
            }
            Effect::MoveSomeCounters { from, to } => {
                counters::moved::some(self, from, to, counters::moved::Least::One)?
            }
            Effect::PutCountersOf { from, to } => counters::put_all_of(self, from, to)?,
            Effect::PutOneOfEachTriggeredCounterKind(to) => {
                counters::put_triggered_kinds(self, to)?
            }
            Effect::PutTriggeredCounters(to) => counters::put_triggered_counters(self, to)?,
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
            Effect::Mana(ManaGain::Choice { player, mana }) => {
                mana::add_instruction(self, player, mana)?
            }
            Effect::Mana(ManaGain::Product { player }) => {
                mana::add_product_instruction(self, player)?
            }
            Effect::Mana(ManaGain::OfKind {
                player,
                kind,
                amount,
                spent_only,
            }) => mana::add_of_kind_instruction(self, player, kind, amount, spent_only)?,
            Effect::Mana(ManaGain::OfOneColor {
                player,
                amount,
                terms,
            }) => mana::add_of_one_color_instruction(self, player, amount, terms, false)?,
            Effect::Mana(ManaGain::TwoColors(mana)) => {
                mana::add_two_colors_instruction(self, *mana)?
            }
            Effect::Mana(ManaGain::Kept {
                player,
                color,
                amount,
                until,
            }) => mana::add_kept_instruction(self, player, color, amount, until)?,
            // The definition check holds it to the end of the turn.
            Effect::Mana(ManaGain::KeptRestricted {
                player,
                color,
                amount,
                until: _,
                spent_only,
            }) => mana::add_kept_restricted_instruction(self, player, color, amount, spent_only)?,
            Effect::Mana(
                ManaGain::InAnyCombination { .. }
                | ManaGain::RestrictedCombination { .. }
                | ManaGain::KeptRestrictedCombination { .. },
            ) => mana::add_combination_instruction(self, *effect)?,
            Effect::Mana(ManaGain::InAnyCombinationOf(mana)) => mana::add_in_colors_of(self, mana)?,
            Effect::Mana(ManaGain::KeptInColors(mana)) => mana::add_kept_in_colors(self, mana)?,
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
            Effect::ExchangeRulesText(first, second, duration) => {
                continuous::rules_text::exchange_instruction(self, first, second, duration)?
            }
            Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::ForLinkedPlayer(_)
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife => linked_life::instruction(self, effect)?,
            Effect::LinkChosen => crate::interpret::named::link_chosen(self)?,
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
            Effect::DealDamageFrom { .. }
            | Effect::DealDamageToThemselves(_)
            | Effect::DealDamageByEach { .. } => {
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
                // "Those creatures" are still the ones the instruction before named.
                let those = self.outcome().objects;
                let added = crate::turn::additional_phases(self.game(), by, after, phases, only)?;
                Outcome {
                    objects: those,
                    ..added
                }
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
                player,
            } => match (object, player) {
                (Some(card), Some(player)) => {
                    delayed_triggers::with_player(self, ability, card, player)?
                }
                (None, Some(player)) => delayed_triggers::for_player(self, ability, player)?,
                _ => delayed_triggers::instruction(self, ability, carrying, object)?,
            },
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
            Effect::FirstToPay {
                players,
                cost,
                paid,
                unpaid,
            } => super::first_to_pay::instruction(self, players, cost, paid, unpaid)?,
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

pub(super) use super::at_once::at_once;
