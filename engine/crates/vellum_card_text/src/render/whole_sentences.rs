//! Sequences of instructions that Oracle text says as one passage of its own, which their
//! clauses written one at a time would not: a sacrifice by the controller of what granted the
//! ability, a look at the top card that may be played or cast, and a choice of which two
//! counters go on at once.

use super::Ctx;
use super::words::list;
use crate::characteristics::Keywords;
use crate::cost::CostPart;
use crate::effect::{Amount, CastFace, ChoiceEffect, Condition, Effect, Objects, Players};
use crate::filter::Filter;
use crate::trigger::TriggerEvent;

impl Ctx {
    /// The clauses of `effects` when they are one of the passages of this module.
    pub(super) fn whole_passage(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.controller_sacrifices_and_draws(effects)
            .or_else(|| self.play_or_cast_top_card(effects))
            .or_else(|| self.pays_mana_value_of_target(effects))
            .or_else(|| self.tails_destroyed(effects))
            .or_else(|| Self::aimed_one_destroyed(effects))
    }

    /// "You may pay {X}. If you do, return another target Zombie creature card with mana value X from
    /// your graveyard to the battlefield": a payment of the target's mana value, which the text
    /// calls X before it names the target.
    fn pays_mana_value_of_target(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::MayPay {
                player: Players::You,
                cost,
            },
            Effect::If {
                condition: Condition::Did,
                then: then @ Effect::ReturnToBattlefield(returned @ Objects::Target(_)),
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        let [CostPart::GenericFor(Amount::ManaValue(priced))] = cost.parts() else {
            return None;
        };
        if priced != returned {
            return None;
        }
        let then = self.effect(then).concat();
        let (card, from) = then.split_once(" from ")?;
        Some(vec![
            "you may pay {X}".to_owned(),
            format!("if you do, {card} with mana value X from {from}"),
        ])
    }

    /// "Flip a coin for each creature that isn't a Demon, Devil, or Imp. Destroy each creature
    /// whose coin comes up tails."
    fn tails_destroyed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Choice(flip @ ChoiceEffect::FlipCoinForEach { .. }),
            Effect::Destroy {
                objects: Objects::Those,
                ..
            },
        ] = effects
        else {
            return None;
        };
        Some(vec![
            self.choice(flip),
            "destroy each creature whose coin comes up tails".to_owned(),
        ])
    }

    /// "Destroy one of those permanents at random": one with a counter, of those the ability's
    /// condition counted, passing over any that is indestructible.
    fn aimed_one_destroyed(effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::ChooseAtRandom(Objects::All {
                filter:
                    Filter::All(
                        [
                            Filter::All([_, Filter::WithCounter(Some(_))]),
                            Filter::Not(Filter::Keywords(Keywords::INDESTRUCTIBLE)),
                        ],
                    ),
                ..
            }),
            Effect::Destroy {
                objects: Objects::Those,
                ..
            },
        ] = effects
        else {
            return None;
        };
        Some(vec!["destroy one of those permanents at random".to_owned()])
    }

    /// "Hold for Ransom's controller sacrifices it and draws a card", in an ability that an
    /// Aura grants, and "this Aura's controller sacrifices it, then draws two cards", in an
    /// Aura's own ability that its controller's opponents activate.
    fn controller_sacrifices_and_draws(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Sacrifice(Objects::Matching(sacrificed, Filter::Any)),
            Effect::Draw {
                player: Players::ControllerOf(drawer),
                count,
            },
        ] = effects
        else {
            return None;
        };
        let sentence = match (sacrificed, drawer, count) {
            (Objects::Granter, Objects::Granter, Amount::Fixed(1)) => {
                format!("{}'s controller sacrifices it and draws a card", self.name)
            }
            (Objects::This, Objects::Those, Amount::Fixed(2)) => {
                format!(
                    "{}'s controller sacrifices it, then draws two cards",
                    self.this
                )
            }
            _ => return None,
        };
        Some(vec![sentence])
    }

    /// "Look at the top card of your library. You may play a land from the top of your library
    /// or cast a spell with mana value less than or equal to the damage dealt from the top of
    /// your library without paying its mana cost. If you don't, put that card into your hand."
    fn play_or_cast_top_card(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::LookAt {
                player: Players::You,
                cards,
            },
            Effect::MayCast {
                player: Players::You,
                card,
                terms,
                free_below: Some(Amount::Plus(1, Amount::Carried)),
                copy: false,
                face: CastFace::Played,
                ..
            },
            Effect::If {
                then: Effect::ReturnToHand(kept),
                otherwise: None,
                ..
            },
        ] = effects
        else {
            return None;
        };
        let damaged = self
            .ability
            .and_then(|ability| ability.trigger())
            .is_some_and(|trigger| matches!(trigger.event, TriggerEvent::DealsDamage { .. }));
        if !damaged || !terms.free || card != cards || kept != cards {
            return None;
        }
        Some(vec![
            format!("look at {}", self.objects(*cards)),
            "you may play a land from the top of your library or cast a spell with mana value \
             less than or equal to the damage dealt from the top of your library without paying \
             its mana cost"
                .to_owned(),
            "if you don't, put that card into your hand".to_owned(),
        ])
    }

    /// "[Do this] or [do that]", but for the choice of which two counters go on at once.
    pub(super) fn one_of_instructions(&mut self, options: &'static [Effect]) -> Vec<String> {
        self.counter_and_one_of_counters(options)
            .unwrap_or_else(|| self.either_instruction(options))
    }

    /// "Choose up to one target creature. Put a +1/+1 counter and a counter from among flying,
    /// first strike, lifelink, or vigilance on it": one choice of which two counters go on at
    /// once.
    fn counter_and_one_of_counters(&mut self, options: &[Effect]) -> Option<Vec<String>> {
        let mut target = None;
        let mut fixed = None;
        let mut names = Vec::new();
        for option in options {
            let Effect::AddCounterKinds {
                objects: Objects::Target(spec),
                kinds: &[(both, 1), (one, 1)],
            } = *option
            else {
                return None;
            };
            if *target.get_or_insert(spec) != spec || *fixed.get_or_insert(both) != both {
                return None;
            }
            names.push(one.name().to_owned());
        }
        let (spec, fixed) = (target?, fixed?);
        if !self.targets.get(spec.index())?.optional {
            return None;
        }
        let chosen = self.target(spec)?;
        Some(vec![
            format!("choose {chosen}"),
            format!(
                "put a {} counter and a counter from among {} on it",
                fixed.name(),
                list(&names, "or")
            ),
        ])
    }
}
