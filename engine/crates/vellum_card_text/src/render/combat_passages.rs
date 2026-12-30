//! Passages about what happened in combat, whose instructions Oracle text words together: the creature
//! that a block destroys and the counter it earns, the counters on a creature that a Wall blocked,
//! and the creature cards that take the place of those that a Wall blocked.

use super::Ctx;
use crate::ability::Behavior;
use crate::effect::{Amount, CarriedPart, Comparison, Condition, Effect, Objects, Players};
use crate::{Ability, AbilityIx, Filter, Zone};

impl Ctx {
    /// "Put X glyph counters on target creature that target Wall blocked this turn, where X is the
    /// power of that blocked creature": counters by the power of the target they go on, whose phrase
    /// names what blocked it. The rest is said of "the creature".
    pub(super) fn counters_on_a_blocked_creature(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            Effect::AddCounters {
                objects: Objects::Target(target),
                kind,
                count: Amount::Power(Objects::Target(counted)),
            },
            rest @ ..,
        ] = effects
        else {
            return None;
        };
        let spec = self.targets.get(target.index()).copied()?;
        spec.blocked_this_turn_by_target?;
        if target != counted {
            return None;
        }
        let on = self.target_phrase(spec);
        self.mentioned.fill(true);
        let mut clauses = vec![format!(
            "put X {} counters on {on}, where X is the power of that blocked creature",
            kind.name()
        )];
        for effect in rest {
            let mut more = self.effect(effect);
            if let Some(first) = more.first_mut()
                && let Some(after) = first.strip_prefix("it ")
            {
                *first = format!("the creature {after}");
            }
            clauses.extend(more);
        }
        Some(clauses)
    }

    /// "For each creature that died this way, put a creature card from the graveyard of the player
    /// who controlled that creature the last time it became blocked by that Wall onto the battlefield
    /// under its owner's control", after the instruction that destroyed them.
    pub(super) fn cards_for_blocked_creatures(
        &mut self,
        effects: &[Effect],
    ) -> Option<Vec<String>> {
        let [
            destroy @ Effect::Destroy {
                objects: Objects::BlockedThisTurnBy(Objects::Target(wall)),
                ..
            },
            Effect::ForEachObject {
                objects: Objects::Matching(Objects::Those, Filter::InZone(Zone::Graveyard)),
                effect:
                    Effect::Choose {
                        player: Players::You,
                        among:
                            Objects::ExceptThose(Objects::InZoneOf {
                                zone: Zone::Graveyard,
                                players:
                                    Players::ControllerWhenBlockedBy {
                                        attacker: Objects::Each,
                                        blocker: Objects::Target(blocker),
                                    },
                                filter,
                            }),
                        optional: false,
                        ..
                    },
            },
            Effect::PutOntoBattlefield(put),
        ] = effects
        else {
            return None;
        };
        if wall != blocker || put.objects != Objects::Those || put.under.is_some() {
            return None;
        }
        let kind = super::filters::Kind::Card(Some(Zone::Graveyard));
        let card = self.noun(*filter, kind).indefinite(kind);
        let spec = self.targets.get(wall.index()).copied()?;
        let named = self.target_noun(spec);
        let mut clauses = self.effect(destroy);
        clauses.push(format!(
            "for each creature that died this way, put {card} from the graveyard of the player who \
             controlled that creature the last time it became blocked by that {named} onto the \
             battlefield under its owner's control"
        ));
        Some(clauses)
    }

    /// "Destroy the other creature at end of combat. At the beginning of the next end step, if that
    /// creature was destroyed this way, put a +1/+1 counter on the first creature": `delayed`, an
    /// ability that carries the two creatures of a block apart, and the one that it makes in turn.
    pub(super) fn destroyed_after_a_block(&self, delayed: &Ability) -> Option<Vec<String>> {
        let Behavior::Data(Effect::Sequence(
            [
                Effect::Destroy {
                    objects: Objects::CarriedPart(CarriedPart::Others),
                    ..
                },
                Effect::If {
                    condition:
                        Condition::Compare(
                            Amount::DestroyedThisWay,
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                    then:
                        Effect::Delay {
                            ability,
                            object: Some(Objects::CarriedPart(CarriedPart::First)),
                            ..
                        },
                    otherwise: None,
                },
            ],
        )) = delayed.body()
        else {
            return None;
        };
        let Behavior::Data(Effect::AddCounters {
            objects: Objects::Carried,
            kind,
            count: Amount::Fixed(1),
        }) = self.ability_at(*ability)?.body()
        else {
            return None;
        };
        Some(vec![
            "destroy the other creature at end of combat".to_owned(),
            format!(
                "at the beginning of the next end step, if that creature was destroyed this way, put \
                 a {} counter on the first creature",
                kind.name()
            ),
        ])
    }

    /// The ability of the face at `ability`.
    fn ability_at(&self, ability: AbilityIx) -> Option<&'static Ability> {
        self.face?.abilities.get(ability.index())
    }
}
