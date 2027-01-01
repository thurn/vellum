//! Checks that apply to one instruction and the operands it reads.

use crate::{CounterEffect, DamageInstruction, TurnEffect};
mod delay;
mod divided;
mod later;
mod operands;
mod stack_targets;

use self::stack_targets::{change_targets_ok, targets_a_spell};
use super::costs::ward_cost_ok;
use super::dice::die_table;
use super::modifications::one_keyword_each;
use super::{Checked, Malformed, Scope, both};
use crate::ManaGain;
use crate::ability::AbilityKind;
use crate::effect::{Amount, Effect, Objects, Players, Recipients};
use crate::ids::Zone;
use crate::prompt::Shape;
use crate::{Filter, PickLimit, TurnStep};

impl Scope<'_> {
    /// One instruction without those it holds: its entry alone, and each of its operands.
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "`later_instruction` names every variant"
    )]
    pub(super) const fn instruction(self, effect: &Effect) -> Checked {
        let source = if self.source.is_missing_for(effect) {
            Err(Malformed::NeedsSource)
        } else {
            Ok(())
        };
        if super::movement::misplaced_destination(effect) {
            return Err(Malformed::Dig);
        }
        if let Err(malformed) = super::both(
            both(
                super::counters::placed_by(self.face, effect),
                both(
                    self.arrival_amounts(effect),
                    self.moves_what_is_there(effect),
                ),
            ),
            both(
                super::prevention::rider(self, effect),
                both(
                    super::costs::restricted_mana(self, effect),
                    both(self.bound(effect), self.followed(effect)),
                ),
            ),
        ) {
            return Err(malformed);
        }
        let entry = match effect {
            _ if super::movement::unsayable_search(effect) => Err(Malformed::SearchRestriction),
            Effect::Keyword(crate::KeywordEffect::Endure { token, .. }) => {
                super::created::sized_token(token)
            }
            Effect::Keyword(crate::KeywordEffect::ExtraTurn(extra)) => self.turn_with_rule(extra),
            Effect::Keyword(crate::KeywordEffect::Ante(_)) => self.only_for_ante(),
            Effect::Keyword(crate::KeywordEffect::Haunt) => super::haunt::effect_in(self.ability),
            Effect::Keyword(crate::KeywordEffect::GainInExile(g)) => self.gained_in_exile(g),
            Effect::Keyword(crate::KeywordEffect::GrantSpellAbility(g)) => self.gained_by_spell(g),
            Effect::Keyword(crate::KeywordEffect::Recover) => super::recover::cost(self.ability),
            Effect::Keyword(crate::KeywordEffect::ReflectPrevented)
                if !super::prevention::reflects(self.ability) =>
            {
                Err(Malformed::PreventionRider)
            }
            Effect::Turn(TurnEffect::EndTurn)
            | Effect::Keyword(crate::KeywordEffect::Combat(crate::CombatEffect::EndCombatPhase))
                if matches!(self.ability.kind(), AbilityKind::Replacement) =>
            {
                Err(Malformed::EndTurn)
            }
            Effect::Keyword(crate::KeywordEffect::ModifyAtRandom(by)) => {
                if matches!(by.duration, crate::Duration::EndOfTurn) {
                    one_keyword_each(by.choices)
                } else {
                    Err(Malformed::NotYet(
                        "a keyword chosen at random for longer than a turn",
                    ))
                }
            }
            Effect::Keyword(keyword) => self.check_keyword(keyword),
            Effect::Manifest(manifest) => manifest.way.check(),
            Effect::Counters(
                CounterEffect::PutOneOfEachTriggeredCounterKind(_)
                | CounterEffect::PutTriggeredCounters(_),
            )
            | Effect::Choice(crate::ChoiceEffect::Counters(
                crate::CounterChoice::RepeatPlacedCounters(_),
            )) => super::trigger::triggered_counter_kinds(self.ability),
            Effect::CreateSizedTokens(sized)
            | Effect::Bring(crate::Bring::SizedTokensArriving(sized, _)) => {
                super::created::sized_token(sized.token)
            }
            Effect::OnStack(crate::StackEffect::Ward) => {
                if ward_cost_ok(self.ability) {
                    match self.ability.cost().parts() {
                        [crate::CostPart::LifeFor(amount)] => self.amount(amount),
                        _ => Ok(()),
                    }
                } else {
                    Err(Malformed::WardCost)
                }
            }
            Effect::OnStack(crate::StackEffect::ChangeTargets { of, how }) => {
                if change_targets_ok(self.ability, of, how) {
                    Ok(())
                } else {
                    Err(Malformed::ChangeTargets)
                }
            }
            Effect::OnStack(crate::StackEffect::RetargetByGreatestReveal { of, .. }) => {
                stack_targets::retargets_what_was_targeted(self.ability, of)
            }
            Effect::OnStack(
                crate::StackEffect::GainControl { of }
                | crate::StackEffect::CopyForEachPermanentOrPlayer(of)
                | crate::StackEffect::CounterThenMayCopy { spell: of, .. }
                | crate::StackEffect::CounterToLibraryEnd(of)
                | crate::StackEffect::CounterToLibraryBottom(of)
                | crate::StackEffect::CounterOntoBattlefield(of, _)
                | crate::StackEffect::ExileRemembered { spell: of, .. },
            ) => {
                if targets_a_spell(self.ability, of) {
                    Ok(())
                } else {
                    Err(Malformed::GainControlOfSpell)
                }
            }
            Effect::OnStack(
                copy @ (crate::StackEffect::CopyTargeting { .. }
                | crate::StackEffect::CopyForEachLegal { .. }
                | crate::StackEffect::CopyForPaidTargets(_)
                | crate::StackEffect::CopyForOtherOpponents),
            ) => stack_targets::copies_the_trigger(*copy),
            Effect::OnStack(crate::StackEffect::DoubleX(spells)) => {
                super::trigger::doubles_x(self.ability, spells)
            }
            Effect::OnStack(crate::StackEffect::SetX { target, .. }) => {
                super::trigger::sets_x(self.ability, target)
            }
            Effect::OnStack(crate::StackEffect::GainsRebound(spells)) => {
                if matches!(spells, Objects::TriggeredOn) {
                    Ok(())
                } else {
                    Err(Malformed::NotYet("rebound given to another spell"))
                }
            }
            Effect::OnStack(
                crate::StackEffect::PlotAsResolves(spells)
                | crate::StackEffect::ExileAndReturnAtEndStep(spells)
                | crate::StackEffect::ExileOnResolveWith(spells, _)
                | crate::StackEffect::SuspendAsResolves(spells, _)
                | crate::StackEffect::MayExileLinkedAsResolves(spells),
            ) => {
                if matches!(
                    spells,
                    Objects::TriggeredOn | Objects::TriggeredOnIn(crate::Zone::Stack)
                ) {
                    Ok(())
                } else {
                    Err(Malformed::NotYet(
                        "a spell exiled as it resolves other than \"that spell\"",
                    ))
                }
            }
            Effect::ReplaceDamage {
                matching,
                rewrite,
                duration,
            } => self.lasting_damage(matching, rewrite, *duration),
            Effect::ReplaceUntil {
                replacement,
                duration,
            } => self.lasting_replacement(replacement, *duration),
            Effect::Turn(TurnEffect::AdditionalStepPhases(
                TurnStep::Upkeep | TurnStep::Draw,
                _,
            )) => Ok(()),
            Effect::Turn(TurnEffect::AdditionalStepPhases(..)) => Err(Malformed::NotYet(
                "additional steps after this phase other than upkeep or draw steps",
            )),
            _ if super::movement::keeps_mana_too_long(effect) => Err(Malformed::KeptMana),
            _ if super::movement::outlasts_no_exile(effect) => Err(Malformed::UntilAnotherExiled),
            Effect::GrantCardAbility(grant) => self.card_grant(grant),
            Effect::ChangeRule { rule, .. } => self.rule(rule),
            Effect::DealDamage {
                to,
                amount: Amount::Divided { spec, total },
            } => {
                let allow_players = match to {
                    Recipients::Both(Players::Target(a), Objects::Target(b))
                        if a.index() == spec.index() && b.index() == spec.index() =>
                    {
                        true
                    }
                    Recipients::Permanents(Objects::Target(a)) if a.index() == spec.index() => {
                        false
                    }
                    Recipients::Players(_)
                    | Recipients::Permanents(_)
                    | Recipients::Both(..)
                    | Recipients::AttackedBy(_)
                    | Recipients::PlayersWho(..)
                    | Recipients::RandomOpponent
                    | Recipients::TargetAndCreatures(_) => {
                        return Err(Malformed::Target);
                    }
                };
                self.divided_target(*spec, *total, allow_players)
            }
            Effect::DealDamage {
                to,
                amount: Amount::DividedEvenly { spec, total },
            } => self.divided_evenly(to, *spec, *total),
            Effect::AddCounters {
                objects,
                count: Amount::Divided { spec, total },
                ..
            } => {
                if !matches!(objects, Objects::Target(a) if a.index() == spec.index()) {
                    return Err(Malformed::Target);
                }
                self.divided_target(*spec, *total, false)
            }
            Effect::Damage(DamageInstruction::PreventDamage {
                to,
                prevention: crate::Prevention::NextAmount(Amount::Divided { spec, total }),
                from,
                side,
                then,
                ..
            }) => {
                if from.is_some() || !matches!(side, crate::PreventSide::To) || then.is_some() {
                    return Err(Malformed::Target);
                }
                let allow_players = match to {
                    Recipients::Both(Players::Target(a), Objects::Target(b))
                        if a.index() == spec.index() && b.index() == spec.index() =>
                    {
                        true
                    }
                    Recipients::Permanents(Objects::Target(a)) if a.index() == spec.index() => {
                        false
                    }
                    Recipients::Players(_)
                    | Recipients::Permanents(_)
                    | Recipients::Both(..)
                    | Recipients::AttackedBy(_)
                    | Recipients::PlayersWho(..)
                    | Recipients::RandomOpponent
                    | Recipients::TargetAndCreatures(_) => {
                        return Err(Malformed::Target);
                    }
                };
                self.divided_target(*spec, *total, allow_players)
            }
            _ if let Some(no) = super::attacked_by::refused(effect, self.ability) => Err(no),
            Effect::Damage(DamageInstruction::PreventDamage {
                to,
                side,
                then: None,
                ..
            }) if !matches!(side, crate::PreventSide::To)
                && !matches!(to, Recipients::Permanents(_)) =>
            {
                Err(Malformed::Target)
            }
            // The effect outlasts the resolution that has the filter's X or players.
            prevent @ Effect::Damage(DamageInstruction::PreventDamage {
                to:
                    Recipients::Permanents(Objects::All { filter, .. })
                    | Recipients::Both(_, Objects::All { filter, .. }),
                ..
            }) if filter.needs_a_resolution() && !super::prevention::keeps_its_target(prevent) => {
                Err(Malformed::ShieldFilter)
            }
            Effect::Counters(CounterEffect::AddCounterOfChoice { kinds, .. })
                if kinds.len() == 1 =>
            {
                Err(Malformed::NoCounters)
            }
            Effect::Counters(CounterEffect::AddCounterKinds { kinds, .. }) => {
                super::counters::kinds_said(kinds)
            }
            Effect::Counters(
                CounterEffect::AddCountersUpTo { most: 0, .. }
                | CounterEffect::AddCountersBy { count: 0, .. }
                | CounterEffect::AddCountersToBoth { count: 0, .. }
                | CounterEffect::EntersWithAdditional {
                    count: Amount::Fixed(0),
                    ..
                },
            )
            | Effect::ReturnTransformed {
                counters: Some((_, 0)),
                ..
            } => Err(Malformed::NoCounters),
            Effect::CounterInto { zone, .. } => match zone {
                Zone::Exile | Zone::Library | Zone::Hand => Ok(()),
                Zone::Battlefield
                | Zone::Graveyard
                | Zone::Stack
                | Zone::Nowhere
                | Zone::Merged
                | Zone::Outside
                | Zone::Ante
                | Zone::Command => Err(Malformed::Countered),
            },
            Effect::CreateCopies {
                except: Some(ix), ..
            }
            | Effect::BecomeCopy {
                except: Some(ix), ..
            }
            | Effect::CopySpell {
                except: Some(ix), ..
            } if !super::replacement::made_exception(self.face, effect, *ix) => {
                Err(Malformed::Copy)
            }
            _ if super::created::attached_conflicts(effect) => {
                Err(Malformed::NotYet("these tokens created attached"))
            }
            Effect::Mana(ManaGain::Choice { .. } | ManaGain::Product { .. })
                if !matches!(self.ability.kind(), AbilityKind::Mana) =>
            {
                Err(Malformed::AddMana)
            }
            Effect::Turn(TurnEffect::RestartGame { .. }) | Effect::Subgame
                if matches!(
                    self.ability.kind(),
                    AbilityKind::Replacement | AbilityKind::Mana
                ) =>
            {
                Err(Malformed::NewGame)
            }
            // Every instruction not matched above.
            _ => self.later_instruction(effect),
        };
        let operands = if matches!(
            effect,
            Effect::DealDamage {
                amount: Amount::Divided { .. } | Amount::DividedEvenly { .. },
                ..
            } | Effect::AddCounters {
                count: Amount::Divided { .. },
                ..
            } | Effect::Damage(
                DamageInstruction::PreventDamage {
                    prevention: crate::Prevention::NextAmount(Amount::Divided { .. }),
                    ..
                } | DamageInstruction::PreventDamage {
                    from: Some(Filter::SharesColorWithActivationMana),
                    ..
                }
            )
        ) {
            Ok(())
        } else if let Effect::AddCounters {
            objects,
            count: Amount::OfEach(amount),
            ..
        } = effect
        {
            // The amount is each permanent's own, which is `Objects::Each` in it.
            let each = Scope {
                for_an_object: true,
                ..self
            };
            both(self.objects(objects), each.amount(amount))
        } else if let Effect::SacrificeChosen {
            player,
            filter,
            count,
            ..
        } = effect
        {
            // The count is each of the players' own, who is "that player" in it.
            let each = Scope {
                for_a_player: true,
                ..self
            };
            both(
                both(self.players(player), self.battlefield_filter(filter)),
                each.amount(count),
            )
        } else if let Effect::Choice(crate::ChoiceEffect::EachChoosesByType { of, .. }) = effect {
            // Read for each chooser, who is "that player" in it.
            let each = Scope {
                for_a_player: true,
                ..self
            };
            each.players(of)
        } else if let Effect::Discard { player, count } = effect {
            let each = Scope {
                for_a_player: self.for_a_player || player.is_each(),
                ..self
            };
            both(self.players(player), each.amount(count))
        } else if let Effect::CreateTokens { player, count, .. } = effect {
            super::created::check_tokens(self, player, count, effect)
        } else if matches!(effect, Effect::Search { .. } | Effect::SearchZones { .. }) {
            self.searches(effect.operands())
        } else {
            self.operands(effect.operands())
        };
        both(source, both(entry, operands))
    }
}
