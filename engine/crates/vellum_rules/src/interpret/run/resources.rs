//! The arms of [`Run::instruction`] for optional actions, mana, tokens and counters.
//!
//! Implements: none. Dispatches each effect instruction to its module.

use vellum_card::{Amount, Arrival, CounterEffect, Effect, ManaGain, Objects, Players};
use vellum_kernel::memos::AbilityKey;

use crate::actions::{discard, sacrifice};
use crate::interpret::{Outcome, bring, may, run::Run};
use crate::zones::{self, counters, proliferate, tokens};
use crate::{card::Stop, continuous, fixed::Full, layout::Layout, mana, replacement};

impl<L: Layout> Run<'_, '_, L> {
    /// "[Player] may [effect]", asked of one chooser as the action itself where it can be.
    pub(super) fn may_instruction(
        &mut self,
        player: Players,
        effect: &'static Effect,
    ) -> Result<Outcome<L>, Stop> {
        Ok(if self.optional_action_taken_already() {
            Outcome::default()
        } else if let Effect::Discard {
            player: discarder,
            count: Amount::Fixed(1),
        } = *effect
            && let Some(chooser) = self.one(player)
            && self.in_turn_order(discarder).eq([chooser])
        {
            crate::coverage::hit(effect);
            let outcome = self.noting_discards(|run| discard::optional_one(run, chooser))?;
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
            let outcome = mana::add_of_one_color_instruction(self, recipient, amount, terms, true)?;
            self.optional_taken(outcome)?
        } else {
            may::instruction(self, player, effect)?;
            self.registers.outcome
        })
    }

    /// Adds the mana `gain` says. `effect` is the instruction that holds it.
    pub(super) fn mana_instruction(
        &mut self,
        effect: &'static Effect,
        gain: ManaGain,
    ) -> Result<Outcome<L>, Stop> {
        Ok(match gain {
            ManaGain::Choice { player, mana } => mana::add_instruction(self, player, mana)?,
            ManaGain::Product { player } => mana::add_product_instruction(self, player)?,
            ManaGain::OfKind {
                player,
                kind,
                amount,
                spent_only,
            } => mana::add_of_kind_instruction(self, player, kind, amount, spent_only)?,
            ManaGain::OfOneColor {
                player,
                amount,
                terms,
            } => mana::add_of_one_color_instruction(self, player, amount, terms, false)?,
            ManaGain::TwoColors(mana) => mana::add_two_colors_instruction(self, *mana)?,
            ManaGain::Kept {
                player,
                color,
                amount,
                until,
            } => mana::add_kept_instruction(self, player, color, amount, until)?,
            // The definition check holds it to the end of the turn.
            ManaGain::KeptRestricted {
                player,
                color,
                amount,
                until: _,
                spent_only,
            } => mana::add_kept_restricted_instruction(self, player, color, amount, spent_only)?,
            ManaGain::InAnyCombination { .. }
            | ManaGain::RestrictedCombination { .. }
            | ManaGain::KeptRestrictedCombination { .. } => {
                mana::add_combination_instruction(self, *effect)?
            }
            ManaGain::InAnyCombinationOf(mana) => mana::add_in_colors_of(self, mana)?,
            ManaGain::KeptInColors(mana) => mana::add_kept_in_colors(self, mana)?,
        })
    }

    /// An instruction that creates tokens, copies or counters, or removes or moves counters.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "`Run::instruction` sends only these here, one arm for each"
    )]
    pub(super) fn resource_instruction(
        &mut self,
        effect: &'static Effect,
    ) -> Result<Outcome<L>, Stop> {
        Ok(match *effect {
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
            Effect::Counters(CounterEffect::AddRandomMissingCounter { objects, kinds }) => {
                counters::random::instruction(self, objects, kinds)?
            }
            Effect::Counters(CounterEffect::AddCounterOfChoice { objects, kinds }) => {
                counters::any::add_of_choice_instruction(self, objects, kinds)?
            }
            Effect::AddCounters {
                objects,
                kind,
                count,
            } => counters::add_instruction(self, objects, kind, count)?,
            Effect::Counters(CounterEffect::AddCountersToBoth {
                first,
                second,
                kind,
                count,
            }) => counters::add_to_both(self, first, second, kind, count)?,
            Effect::Counters(CounterEffect::AddCounterKinds { objects, kinds }) => {
                counters::put_kinds(self, objects, kinds)?
            }
            Effect::Counters(CounterEffect::DistributeCounters {
                objects,
                kind,
                count,
                some,
            }) => counters::distribute::instruction(self, objects, kind, count, some)?,
            Effect::Counters(CounterEffect::DistributeCountersBy { .. }) => {
                counters::distribute::counted(self, effect)?
            }
            Effect::AddPlayerCounters {
                player,
                kind,
                count,
            } => counters::add_player_instruction(self, player, kind, count)?,
            Effect::Proliferate => proliferate::instruction(self)?,
            Effect::Counters(CounterEffect::RemoveCounters {
                objects,
                kind,
                count,
                up_to,
            }) => counters::remove_instruction(self, objects, kind, count, up_to)?,
            Effect::Counters(CounterEffect::RemovePlayerCounters {
                player,
                kind,
                count,
                up_to,
            }) => counters::any::remove_player_instruction(self, player, kind, count, up_to)?,
            Effect::Counters(CounterEffect::RemoveAllCounters(objects)) => {
                counters::remove_all_instruction(self, objects)?
            }
            Effect::Counters(CounterEffect::RemoveAllCountersFrom(from)) => {
                counters::any::remove_all_from(self, from)?
            }
            Effect::Counters(CounterEffect::DoubleCounters { objects, kind }) => {
                counters::double(self, objects, kind)?
            }
            Effect::Counters(CounterEffect::DoublePlayerCounters { player, kind }) => {
                counters::double::double_player(self, player, kind)?
            }
            Effect::Counters(CounterEffect::MoveCounter { kind, from, to }) => {
                counters::move_one(self, kind, from, to)?
            }
            Effect::Counters(CounterEffect::MoveOneOfEachMissingCounter { from, to }) => {
                counters::moved::one_of_each_missing(self, from, to)?
            }
            Effect::Counters(CounterEffect::MoveSomeCounters { from, to }) => {
                counters::moved::some(self, from, to, counters::moved::Least::One)?
            }
            Effect::Counters(CounterEffect::PutCountersOf { from, to }) => {
                counters::put_all_of(self, from, to)?
            }
            Effect::Counters(CounterEffect::PutOneOfEachTriggeredCounterKind(to)) => {
                counters::put_triggered_kinds(self, to)?
            }
            Effect::Counters(CounterEffect::PutTriggeredCounters(to)) => {
                counters::put_triggered_counters(self, to)?
            }
            Effect::Counters(CounterEffect::AddCountersBy {
                player,
                objects,
                kind,
                count,
            }) => counters::add_by(self, player, objects, kind, count)?,
            Effect::Counters(CounterEffect::AddCountersUpTo {
                objects,
                kind,
                most,
            }) => counters::up_to::instruction(self, objects, kind, most)?,
            Effect::Counters(CounterEffect::EntersWithAdditional {
                spells,
                kind,
                count,
            }) => replacement::enters_with_additional(self, spells, kind, count)?,
            _ => unreachable!("`Run::instruction` sends only token and counter instructions"),
        })
    }

    /// A declined action and an instruction adding zero mana have an empty outcome.
    #[cold]
    #[inline(never)]
    pub(super) fn mark_ability_used(&mut self) -> Result<Outcome<L>, Full> {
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
