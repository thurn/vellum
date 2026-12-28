//! Checks that apply to one instruction and the operands it reads.

mod divided;
mod operands;
mod stack_targets;

use self::stack_targets::{change_targets_ok, targets_a_spell};
use super::costs::ward_cost_ok;
use super::dice::die_table;
use super::modifications::one_keyword_each;
use super::trigger::counts_damage;
use super::{Checked, Malformed, Scope, both};
use crate::ability::AbilityKind;
use crate::effect::{Amount, Effect, Objects, Players, Recipients};
use crate::ids::Zone;
use crate::prompt::Shape;
use crate::{Filter, PickLimit, TurnStep};

impl Scope<'_> {
    /// One instruction without those it holds: its entry alone, and each of its operands.
    #[allow(clippy::too_many_lines)] // Each instruction is classified in one match.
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
                self.arrival_amounts(effect),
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
            Effect::EndTurn | Effect::Keyword(crate::KeywordEffect::EndCombatPhase)
                if matches!(self.ability.kind(), AbilityKind::Replacement) =>
            {
                Err(Malformed::EndTurn)
            }
            Effect::Keyword(keyword) => self.check_keyword(keyword),
            Effect::PutOneOfEachTriggeredCounterKind(_) => {
                super::trigger::triggered_counter_kinds(self.ability)
            }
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
            Effect::OnStack(
                crate::StackEffect::GainControl { of }
                | crate::StackEffect::CopyForEachPermanentOrPlayer(of)
                | crate::StackEffect::CounterThenMayCopy { spell: of, .. }
                | crate::StackEffect::CounterToLibraryEnd(of),
            ) => {
                if targets_a_spell(self.ability, of) {
                    Ok(())
                } else {
                    Err(Malformed::GainControlOfSpell)
                }
            }
            Effect::OnStack(
                copy @ (crate::StackEffect::CopyTargeting { .. }
                | crate::StackEffect::CopyForEachLegal { .. }),
            ) => stack_targets::copies_the_trigger(*copy),
            Effect::OnStack(crate::StackEffect::DoubleX(spells)) => {
                super::trigger::doubles_x(self.ability, spells)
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
                | crate::StackEffect::ExileAndReturnAtEndStep(spells),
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
            Effect::AdditionalStepPhases(TurnStep::Upkeep | TurnStep::Draw, _) => Ok(()),
            Effect::AdditionalStepPhases(..) => Err(Malformed::NotYet(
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
            Effect::PreventDamage {
                to,
                prevention: crate::Prevention::NextAmount(Amount::Divided { spec, total }),
                from,
                side,
                then,
                ..
            } => {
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
            Effect::PreventDamage {
                to,
                side,
                then: None,
                ..
            } if !matches!(side, crate::PreventSide::To)
                && !matches!(to, Recipients::Permanents(_)) =>
            {
                Err(Malformed::Target)
            }
            // The effect outlasts the resolution that has the filter's X or players.
            prevent @ Effect::PreventDamage {
                to:
                    Recipients::Permanents(Objects::All { filter, .. })
                    | Recipients::Both(_, Objects::All { filter, .. }),
                ..
            } if filter.needs_a_resolution() && !super::prevention::keeps_its_target(prevent) => {
                Err(Malformed::ShieldFilter)
            }
            Effect::AddCounterOfChoice { kinds, .. } if kinds.len() == 1 => {
                Err(Malformed::NoCounters)
            }
            Effect::AddCounterKinds { kinds, .. } => super::counters::kinds_said(kinds),
            Effect::AddCountersUpTo { most: 0, .. }
            | Effect::AddCountersToBoth { count: 0, .. }
            | Effect::EntersWithAdditional {
                count: Amount::Fixed(0),
                ..
            }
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
            } if !super::replacement::plain_exception(self.face, *ix) => Err(Malformed::Copy),
            _ if super::created::attached_conflicts(effect) => {
                Err(Malformed::NotYet("these tokens created attached"))
            }
            Effect::AddMana { .. } | Effect::AddProduct { .. }
                if !matches!(self.ability.kind(), AbilityKind::Mana) =>
            {
                Err(Malformed::AddMana)
            }
            Effect::RestartGame { .. } | Effect::Subgame
                if matches!(
                    self.ability.kind(),
                    AbilityKind::Replacement | AbilityKind::Mana
                ) =>
            {
                Err(Malformed::NewGame)
            }
            Effect::LoseLifeUnlessEach { cost, life, .. } => self.cost_each_time(cost, *life),
            // As that instruction does, it asks each player for one discard or sacrifice.
            Effect::EachMayPay { cost, .. } => self.cost_each_time(cost, 1),
            Effect::MayCast {
                copy: true,
                any_number: true,
                face,
                free_below,
                ..
            } if !matches!(face, crate::CastFace::Up) || free_below.is_some() => {
                Err(Malformed::NotYet("copies of cards cast within a limit"))
            }
            // Its cost is the ability's, paid for each age counter: mana alone, life alone,
            // permanents sacrificed or cards discarded.
            Effect::CumulativeUpkeep => {
                let cost = self.ability.cost();
                match cost.parts() {
                    [] => Ok(()),
                    [
                        crate::CostPart::Chosen(
                            crate::CostAction::Sacrifice,
                            crate::Chosen {
                                zone: Zone::Battlefield,
                                measure: crate::Measure::Count(1..),
                                ..
                            },
                        )
                        | crate::CostPart::Chosen(
                            crate::CostAction::Discard,
                            crate::Chosen {
                                zone: Zone::Hand,
                                other: false,
                                measure: crate::Measure::Count(1..),
                                ..
                            },
                        ),
                    ] if super::no_mana(cost) => Ok(()),
                    [crate::CostPart::Life(n)] if *n > 0 && super::no_mana(cost) => Ok(()),
                    _ => Err(Malformed::Cost),
                }
            }
            Effect::Modify {
                objects,
                modifications,
                ..
            } => self.resolved_modifications(objects, modifications),
            // Two or more keywords, one each, for the controller to choose among.
            Effect::ModifyByChoice(by) => one_keyword_each(by.choices),
            // One object, picked: a hidden pick may take up to `most`, one pick at a time.
            Effect::Choose { prompt, hidden, .. }
                if !(matches!(prompt.purpose.shape(), Shape::Pick)
                    && (prompt.most == 1 || (*hidden && prompt.most > 1))) =>
            {
                Err(Malformed::Chosen)
            }
            Effect::Choose {
                hidden: true,
                optional,
                among,
                ..
            } if !super::movement::hidden_choice(*among, *optional) => Err(Malformed::Chosen),
            Effect::ChooseCards { prompt, .. }
                if !matches!(prompt.purpose.shape(), Shape::Pick) =>
            {
                Err(Malformed::Chosen)
            }
            // One of each kind needs the kinds.
            Effect::ChooseCards {
                among,
                limit: PickLimit::OneOfEach,
                ..
            } if !matches!(among, Objects::Matching(_, Filter::AnyOf(_))) => Err(Malformed::Chosen),
            Effect::ChooseCards { limit, .. } if limit.many_valued() => Err(Malformed::Chosen),
            Effect::ChooseCards {
                among,
                count,
                limit: PickLimit::OneOfEachInOrder | PickLimit::MostOfEach,
                ..
            } if !matches!((among, count), (Objects::Matching(_, Filter::AnyOf(kinds)), Amount::Fixed(n))
                if *n as usize == kinds.len()) =>
            {
                Err(Malformed::Chosen)
            }
            Effect::MayCast {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::MayCastUpTo {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            } => Err(Malformed::CastPlayer),
            // Only the options of a cast face up are priced with it.
            Effect::MayCast {
                terms: crate::CastTerms {
                    instead: Some(_), ..
                },
                face,
                ..
            } if !matches!(face, crate::CastFace::Up) => Err(Malformed::NotYet(
                "CastTerms::instead of a cast that is not face up",
            )),
            _ if super::casting::substitute_conflicts(effect) => Err(Malformed::NotYet(
                "MayCast::instead beside free, a limit or another face",
            )),
            Effect::ExileUntil {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::RevealUntil {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::RevealUntilCounted {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }
            | Effect::Discover {
                player: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            } => Err(Malformed::ExilePlayer),
            Effect::ExileUntil {
                matching: crate::ExileMatch::SharesTypeWithTriggeringSpell,
                ..
            } if !matches!(self.ability.trigger(), Some(trigger) if trigger.event.is_cast()) => {
                Err(Malformed::TriggeredOn)
            }
            Effect::MayCast {
                terms, free_below, ..
            } => self.offered(terms, free_below.is_some()),
            Effect::MayCastUpTo { terms, .. } => super::costs::offered_up_to_terms(terms),
            Effect::PermitCast { terms, .. } => self.permitted(terms),
            Effect::PermitCastFreeFor { terms, .. } => self.permitted_free_for(terms),
            // What a permanent enters changed to is settled as it arrives, so it reads nothing.
            Effect::PutOntoBattlefield(crate::PutOnto { changed, .. })
                if !super::movement::enters_changed(changed) =>
            {
                Err(Malformed::NotYet(
                    "PutOnto::changed with other than added or set card types, a subtype, keywords, a granted ability, a fixed base power and toughness or losing all abilities",
                ))
            }
            Effect::PutOntoBattlefield(crate::PutOnto { changed, .. })
            | Effect::PutOntoAttached {
                put: crate::PutOnto { changed, .. },
                ..
            } if !super::movement::grants_listed(changed, self.face.grants.len()) => {
                Err(Malformed::Grant)
            }
            // "An opponent's control" is `EachOpponent`, one of whom the controller chooses.
            Effect::PutOntoBattlefield(crate::PutOnto {
                under: Some(Players::EachPlayer | Players::EachOther(_)),
                ..
            })
            | Effect::ReturnTransformed {
                under: Some(Players::EachPlayer | Players::EachOpponent | Players::EachOther(_)),
                ..
            }
            | Effect::ReturnTransformedAttached(crate::TransformedAttached {
                under: Players::EachPlayer | Players::EachOpponent | Players::EachOther(_),
                ..
            }) => Err(Malformed::Under),
            Effect::ReturnTransformedAttached(attached) if !attached.names_one_host() => Err(
                Malformed::NotYet("a card returned attached to one of several hosts"),
            ),
            Effect::PutOntoAttached { put, .. }
                if super::attach::attaches_each(put, self.ability) =>
            {
                self.instruction(&Effect::PutOntoBattlefield(put))
            }
            Effect::PutOntoAttached { .. } => Err(Malformed::PutOntoAttached),
            Effect::Bring(crate::Bring::PutBlocking { put, .. }) => {
                if put.attacking.is_some() || put.attacking_if.is_some() {
                    return Err(Malformed::NotYet(
                        "a card put onto the battlefield both attacking and blocking",
                    ));
                }
                self.instruction(&Effect::PutOntoBattlefield(put))
            }
            Effect::Dig { .. } => super::movement::dig(effect),
            Effect::DealDamageFromExcess { .. }
            | Effect::DealDamageExcess { .. }
            | Effect::DealDamageUnpreventable { .. } => super::prevention::damage(effect),
            Effect::Delay {
                ability,
                carrying,
                object,
                player,
            } => {
                let abilities = self.face.abilities;
                let delayed = operands::beside_player(*player, *object, *carrying)
                    && ability.index() < abilities.len()
                    && match abilities[ability.index()].trigger() {
                        Some(trigger) => {
                            trigger.delayed
                                && !trigger.exact_turn
                                && (!trigger.that_phase || carrying.is_none())
                                && (carrying.is_none() || !counts_damage(trigger))
                                // Nobody is remembered for it: `delay_about` does that.
                                && !matches!(trigger.whose, Players::ThatPlayer)
                                && (trigger.until.is_none()
                                    || ((super::trigger::watches_carried(trigger)
                                        // About the attack: what is carried is for the effect.
                                        || matches!(
                                            trigger.event,
                                            crate::TriggerEvent::PlayerAttacks(_)
                                        ))
                                        && object.is_some()
                                        && super::trigger::carries_until(trigger))
                                    || (matches!(object, Some(Objects::Those))
                                        && super::trigger::while_exiled(trigger)))
                                && !matches!(trigger.event, crate::TriggerEvent::Reflexive)
                        }
                        None => false,
                    }
                    && !matches!(
                        object,
                        Some(
                            Objects::All { .. }
                                | Objects::InZoneOf { .. }
                                | Objects::CardsIn { .. }
                                | Objects::ExiledWithThis
                                | Objects::LastExiledCreatureWithThis
                                | Objects::ChosenPermanent
                                | Objects::Pair
                                | Objects::LibraryTop { .. }
                                | Objects::LibraryBottom { .. }
                                | Objects::Matching(..)
                        )
                    )
                    // "That token and the exiled card", or what this was attached to and the like.
                    && !matches!(
                        object,
                        Some(Objects::And(first, second))
                            if !matches!(
                                (first, second),
                                (&Objects::Those, &Objects::ExiledThisWay)
                                    | (&Objects::AttachedTo, &Objects::Those)
                                    | (&Objects::Target(_), &Objects::Paid(crate::CostAction::Sacrifice))
                            )
                    );
                if delayed {
                    Ok(())
                } else {
                    Err(Malformed::Delayed)
                }
            }
            Effect::GrantTrigger { ability, player } => {
                super::trigger::granted(self.face, *ability, player.is_some())
            }
            // A reflexive ability is one of the face's own, written with `Trigger::REFLEXIVE`.
            Effect::Reflexive {
                condition,
                ability,
                carrying,
                ..
            } => {
                if !super::is_reflexive(self.face.abilities, *ability) {
                    Err(Malformed::Delayed)
                } else if let Some(condition) = condition
                    && let Err(malformed) = self.condition(condition)
                {
                    Err(malformed)
                } else if let Some(carrying) = carrying {
                    self.amount(carrying)
                } else {
                    Ok(())
                }
            }
            Effect::AddManaInAnyCombination { colors, .. }
            | Effect::AddManaKeptInColors(crate::KeptManaInColors { colors, .. })
                if !colors.is_multicolored() =>
            {
                Err(Malformed::ManaCombination)
            }
            Effect::ExtraTurn(_, Some(ability)) => self.in_extra_turn(*ability),
            Effect::GetEmblem { emblem, .. } => super::check_emblem(emblem),
            Effect::RollDie(crate::Roll { sides, results, .. }) => die_table(*sides, results),
            Effect::MayPay { cost, .. } => self.offered_cost(cost),
            Effect::FirstToPay { cost, paid, .. } => {
                if matches!(cost.parts(), [crate::CostPart::Life(_)])
                    && cost.mana.is_same_as(&crate::ManaCost::generic(0))
                    && matches!(**paid, Effect::PutIntoGraveyard(_))
                {
                    Ok(())
                } else {
                    Err(Malformed::Choose)
                }
            }
            Effect::MayPayAnyTimes { cost, .. } => super::costs::any_times_cost(cost),
            Effect::MayPayBoundedX { cost, .. } => super::costs::bounded_x_cost(cost),
            Effect::MayPayUpTo { cost, most, .. } => super::costs::up_to_cost(cost, *most),
            Effect::ChangeMana {
                change:
                    crate::ManaChange::Adds {
                        added: crate::Added::AnyColor(0),
                        ..
                    },
                ..
            } => Err(Malformed::ManaChange),
            Effect::ChangeMana { change, .. } if !change.adds_what_it_asks() => {
                Err(Malformed::ManaChange)
            }
            Effect::ChooseValue {
                kind: crate::continuous::ChosenKind::Number { min, max },
                ..
            } if *min > *max => Err(Malformed::Chosen),
            Effect::ChooseValue {
                kind,
                among: Some(filter),
                ..
            } if !matches!(
                (*kind, **filter),
                (crate::continuous::ChosenKind::CardName, _)
                    | (
                        crate::continuous::ChosenKind::CardType,
                        crate::Filter::Types(_) | crate::Filter::Not(&crate::Filter::Types(_))
                    )
                    | (
                        crate::continuous::ChosenKind::Player,
                        crate::Filter::Whose(_)
                    )
            ) =>
            {
                Err(Malformed::ChosenAmong)
            }
            Effect::Choice(crate::ChoiceEffect::NoteUnnotedCreatureType) => {
                super::trigger::notes_creature_type(self.ability)
            }
            Effect::Choice(choice @ crate::ChoiceEffect::ChooseUnchosenCardCopy(_)) => {
                super::choices::copies_unchosen(self.ability, choice)
            }
            Effect::Choice(choice) => super::choices::choice(choice),
            Effect::Sequence(_)
            | Effect::CreateTokensWithCounters(_)
            | Effect::CreateTokensBlocking(_)
            | Effect::If { .. }
            | Effect::FirstWilling(..)
            | Effect::May { .. }
            | Effect::Unless { .. }
            | Effect::UnlessAny { .. }
            | Effect::ForEachPlayer { .. }
            | Effect::ForLinkedPlayer(_)
            | Effect::ReplaceNextDraw { .. }
            | Effect::ForEachObject { .. }
            | Effect::ForEachColor(_)
            | Effect::WithSavedCount(..)
            | Effect::OneOf(_)
            | Effect::Repeat { .. }
            | Effect::Choose { .. }
            | Effect::ChooseCards { .. }
            | Effect::KeepByPowerSacrificeRest { .. }
            | Effect::KeepUpToSacrificeRest { .. }
            | Effect::KeepAndSacrificeRest { .. }
            | Effect::KeepByTypeSacrificeRest { .. }
            | Effect::KeepByTypeDestroyRest { .. }
            | Effect::SacrificeChosen { .. }
            | Effect::ChooseAtRandom(_)
            | Effect::ChooseRandomUpTo { .. }
            | Effect::ChooseFor(_)
            | Effect::LookAt { .. }
            | Effect::ChooseValue { .. }
            | Effect::Counter(_)
            | Effect::CopySpell { .. }
            | Effect::Destroy { .. }
            | Effect::Regenerate(_)
            | Effect::Tap(_)
            | Effect::Untap(_)
            | Effect::SkipNextUntap(_)
            | Effect::Unattach(_)
            | Effect::ReattachAura { .. }
            | Effect::ExiledInstead { .. }
            | Effect::PhaseOut(_)
            | Effect::PhaseOutUntilThisLeaves(_)
            | Effect::Goad(_)
            | Effect::SetPrepared { .. }
            | Effect::Exile(_)
            | Effect::Airbend(_)
            | Effect::ExileUntilThisLeaves(_)
            | Effect::ExileLinked(_)
            | Effect::Sacrifice(_)
            | Effect::ReturnToHand(_)
            | Effect::PutIntoGraveyard(_)
            | Effect::ReturnToBattlefield(_)
            | Effect::PutOntoBattlefield(_)
            | Effect::ReturnTransformed { .. }
            | Effect::ReturnTransformedAttached(_)
            | Effect::ReturnFlipped(_)
            | Effect::Transform(_)
            | Effect::Meld(_)
            | Effect::MeldAttacking(_)
            | Effect::Flip(_)
            | Effect::BecomeBlocked(_)
            | Effect::TurnFaceUp(_)
            | Effect::TurnFaceDown(_)
            | Effect::Doors { .. }
            | Effect::Reveal(_)
            | Effect::RevealUntil { .. }
            | Effect::RevealUntilCounted { .. }
            | Effect::PutIntoLibrary { .. }
            | Effect::PutBack { .. }
            | Effect::PutAnyOnBottom { .. }
            | Effect::ExchangeZones(_)
            | Effect::Shuffle { .. }
            | Effect::ChangeSpeed { .. }
            | Effect::ShuffleInto { .. }
            | Effect::ShuffleTogether { .. }
            | Effect::ExileUntil { .. }
            | Effect::Wish { .. }
            | Effect::Bring(_)
            | Effect::Search { .. }
            | Effect::SearchZones { .. }
            | Effect::Draw { .. }
            | Effect::Discard { .. }
            | Effect::DiscardCards(_)
            | Effect::DiscardUpTo { .. }
            | Effect::DiscardAtRandom { .. }
            | Effect::DiscardAnyNumberAtRandom { .. }
            | Effect::Mill { .. }
            | Effect::Manifest(_)
            | Effect::Fateseal { .. }
            | Effect::Scry { .. }
            | Effect::Surveil { .. }
            | Effect::Explore(_)
            | Effect::Discover { .. }
            | Effect::ManifestDread(_)
            | Effect::Amass { .. }
            | Effect::Subgame
            | Effect::FlipCoin(_)
            | Effect::Throw(_)
            | Effect::DealDamage { .. }
            | Effect::PreventDamage { .. }
            | Effect::GainLife { .. }
            | Effect::LoseLife { .. }
            | Effect::SetLife { .. }
            | Effect::CreateTokens { .. }
            | Effect::CreateTokensTogether(..)
            | Effect::CreateCopies { .. }
            | Effect::BecomeCopy { .. }
            | Effect::Mutate(_)
            | Effect::AddCounters { .. }
            | Effect::AddCounterOfChoice { .. }
            | Effect::AddRandomMissingCounter { .. }
            | Effect::Earthbend { .. }
            | Effect::Assimilate(_)
            | Effect::AddPlayerCounters { .. }
            | Effect::DistributeCounters { .. }
            | Effect::DistributeCountersBy { .. }
            | Effect::MayPayAnyLife { .. }
            | Effect::MayPayAnyCounters { .. }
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
            | Effect::AddCountersUpTo { .. }
            | Effect::EntersWithAdditional { .. }
            | Effect::Monstrosity(_)
            | Effect::Adapt(_)
            | Effect::MarkAbilityUsed
            | Effect::ItBecomes(_)
            | Effect::Proliferate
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
            | Effect::ChangeText { .. }
            | Effect::NoteLifeTotal(_)
            | Effect::LinkPlayer(_)
            | Effect::NoteLifeLost
            | Effect::GainLinkedLife
            | Effect::ExchangeLife { .. }
            | Effect::ExchangeLifeAndPower { .. }
            | Effect::ExchangeLifeAndToughness { .. }
            | Effect::ExchangeLifeBetween(_)
            | Effect::ExchangeControl(..)
            | Effect::DealDamageSplit { .. }
            | Effect::DamageTargetAndCreatures { .. }
            | Effect::DealDamageToPlayerOrPlaneswalker { .. }
            | Effect::DealDamageFrom { .. }
            | Effect::Fight(..)
            | Effect::MutualDamage { .. }
            | Effect::DealDamageToThemselves(_)
            | Effect::DealDamageByEach { .. }
            | Effect::Attach { .. }
            | Effect::EquipPlaneswalker(_)
            | Effect::ChangeMana { .. }
            | Effect::GainGraveyardCast { .. }
            | Effect::UntapUpTo { .. }
            | Effect::WinGame(_)
            | Effect::TakeDesignation { .. }
            | Effect::VentureIntoUndercity { .. }
            | Effect::Venture { .. }
            | Effect::RingTempts(_)
            | Effect::LoseGame(_)
            | Effect::ControlPlayer(..)
            | Effect::RestartGame { .. }
            | Effect::EndTurn
            | Effect::AdditionalStep(_)
            | Effect::AdditionalPhases { .. }
            | Effect::PhasesAfterSecondMain(_)
            | Effect::RollAgain
            | Effect::OnStack(
                crate::StackEffect::CounterOpponentsUnlessPaid(_)
                | crate::StackEffect::ExileOtherSpellsAndCounterAbilities,
            )
            | Effect::ExtraTurn(_, None) => Ok(()),
        };
        let operands = if matches!(
            effect,
            Effect::DealDamage {
                amount: Amount::Divided { .. } | Amount::DividedEvenly { .. },
                ..
            } | Effect::AddCounters {
                count: Amount::Divided { .. },
                ..
            } | Effect::PreventDamage {
                prevention: crate::Prevention::NextAmount(Amount::Divided { .. }),
                ..
            }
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
                both(self.players(player), self.filter(filter)),
                each.amount(count),
            )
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
