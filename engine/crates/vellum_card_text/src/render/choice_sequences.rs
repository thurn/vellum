//! Sequences of instructions that Oracle text says in one sentence of their own.

use super::Ctx;
use super::filters::Kind;
use crate::effect::{Amount, Effect, Objects, Players, Regeneration};
use crate::phrases::NONBASIC_LANDWALK_TYPES;
use crate::{
    Chosen, ChosenKind, CombatSide, Condition, CostAction, CostPart, CounterKind, Duration, Filter,
    Keywords, Measure, Modification, OpponentsChoice, PreventSide, Prevention, Recipients, Subtype,
    Supertypes, TargetSpec, Types, Zone,
};
use vellum_card::DamageInstruction;

/// The first two targets together.
const BOTH: Objects = Objects::And(
    &Objects::Target(crate::index::SpecIx::new(0)),
    &Objects::Target(crate::index::SpecIx::new(1)),
);

/// Each basic land type with the walk that reads it (CR 702.14a).
const WALKS: [(Subtype, Keywords); 5] = [
    (Subtype::Plains, Keywords::PLAINSWALK),
    (Subtype::Island, Keywords::ISLANDWALK),
    (Subtype::Swamp, Keywords::SWAMPWALK),
    (Subtype::Mountain, Keywords::MOUNTAINWALK),
    (Subtype::Forest, Keywords::FORESTWALK),
];

impl Ctx {
    /// The words of `effects`, where the card says them unlike its instructions one by one.
    pub(super) fn printed_sequence(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        self.landwalk_of_sacrificed(effects)
            .or_else(|| self.one_of_two_exiled(effects))
            .or_else(|| self.copy_of_opponents_choice(effects))
            .or_else(|| self.one_of_two_sacrificed(effects))
            .or_else(|| self.one_sacrificed_other_countered(effects))
            .or_else(|| self.sacrifice_supertype_or_else(effects))
            .or_else(|| self.sacrifice_kind_then(effects))
            .or_else(|| self.tap_and_give_away(effects))
            .or_else(|| self.cards_for_each_exiled(effects))
            .or_else(|| self.unless_sacrificing(effects))
            .or_else(|| self.tap_blockers_and_prevent(effects))
    }

    /// "Target creature gains landwalk of each of the land types of the sacrificed land until
    /// end of turn": one condition for each land type, the basic ones first, each adding its walk
    /// (`landwalk_of_each_land_type!`).
    fn landwalk_of_sacrificed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        if effects.len() != WALKS.len() + NONBASIC_LANDWALK_TYPES.len() {
            return None;
        }
        let basic = WALKS
            .into_iter()
            .map(|(subtype, walk)| (subtype, Modification::AddKeywords(walk)));
        let nonbasic = NONBASIC_LANDWALK_TYPES
            .into_iter()
            .zip(0..)
            .map(|(subtype, index)| (subtype, Modification::grant(index)));
        let mut gaining = None;
        for (effect, (subtype, part)) in effects.iter().zip(basic.chain(nonbasic)) {
            let Effect::If {
                condition: Condition::Is(Objects::Paid(CostAction::Sacrifice), filter),
                then:
                    &Effect::Modify {
                        objects,
                        modifications: &[added],
                        duration: Duration::EndOfTurn,
                    },
                otherwise: None,
            } = *effect
            else {
                return None;
            };
            if filter != Filter::Subtype(subtype)
                || added != part
                || gaining.is_some_and(|first| first != objects)
            {
                return None;
            }
            gaining = Some(objects);
        }
        let objects = self.objects(gaining?);
        Some(vec![format!(
            "{objects} gains landwalk of each of the land types of the sacrificed land until end \
             of turn"
        )])
    }

    /// "Their controller chooses and sacrifices one of them. Return the other to its owner's
    /// hand": the choice is made first, so that the other is known if the sacrifice can't be
    /// made (CR 609.3).
    fn one_of_two_sacrificed(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, second] = self.targets[..] else {
            return None;
        };
        // The choice and both branches must name exactly the two targets, each the other way
        // round, or the words would say something the card doesn't do.
        let (one, other) = (
            Objects::Target(crate::index::SpecIx::new(0)),
            Objects::Target(crate::index::SpecIx::new(1)),
        );
        let [
            Effect::Choose {
                player: Players::ControllerOf(whose),
                among: among @ Objects::And(a, b),
                prompt,
                optional: false,
                hidden: false,
            },
            Effect::If {
                condition: Condition::Is(Objects::Those, Filter::OneOf(chosen)),
                then: Effect::Sequence([Effect::Sacrifice(lost), Effect::ReturnToHand(kept)]),
                otherwise:
                    Some(Effect::Sequence(
                        [
                            Effect::Sacrifice(lost_else),
                            Effect::ReturnToHand(kept_else),
                        ],
                    )),
            },
        ] = *effects
        else {
            return None;
        };
        if whose != among
            || (*a, *b) != (one, other)
            || prompt.most != 1
            || *chosen != one
            || (*lost, *kept) != (one, other)
            || (*lost_else, *kept_else) != (other, one)
            || first != TargetSpec::creature()
            || second != TargetSpec::creature().controlled_by_target(0)
        {
            return None;
        }
        self.mentioned[0] = true;
        self.mentioned[1] = true;
        Some(vec![
            "choose two target creatures controlled by the same player".to_owned(),
            "their controller chooses and sacrifices one of them".to_owned(),
            "return the other to its owner's hand".to_owned(),
        ])
    }

    /// "Choose two target creatures controlled by the same player. Exile one of those creatures
    /// and put two +1/+1 counters on the other": the one chosen leaves before the counters are
    /// put on both, so only the other gets them.
    fn one_of_two_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, second] = self.targets[..] else {
            return None;
        };
        let [
            // Mandatory while both targets are legal, and optional with one.
            Effect::If {
                then:
                    Effect::Choose {
                        player: Players::You,
                        among: Objects::And(..),
                        ..
                    },
                ..
            },
            Effect::Exile(Objects::Those),
            Effect::AddCounters {
                objects: Objects::And(..),
                kind: CounterKind::PlusOne,
                count: Amount::Fixed(2),
            },
        ] = effects
        else {
            return None;
        };
        if first != TargetSpec::creature()
            || second != TargetSpec::creature().controlled_by_target(0)
        {
            return None;
        }
        self.mentioned[0] = true;
        self.mentioned[1] = true;
        Some(vec![
            "choose two target creatures controlled by the same player".to_owned(),
            "exile one of those creatures and put two +1/+1 counters on the other".to_owned(),
        ])
    }

    /// "An opponent chooses target creature they control. Create a token that's a copy of that
    /// creature": who chooses is said first, where the target is then copied.
    fn copy_of_opponents_choice(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [spec] = self.targets[..] else {
            return None;
        };
        if spec.chosen_by_opponent != Some(OpponentsChoice::TheyControl)
            || !matches!(effects.first(), Some(Effect::CreateCopies { .. }))
        {
            return None;
        }
        let target = self.target_phrase(TargetSpec {
            chosen_by_opponent: None,
            ..spec
        });
        self.mentioned[0] = true;
        let mut clauses = self.sequence_bounding_x(effects);
        clauses.insert(0, format!("an opponent chooses {target} they control"));
        Some(clauses)
    }

    /// "Choose two target creatures controlled by the same opponent. That player chooses and
    /// sacrifices one of those creatures. Put a -1/-1 counter on the other."
    fn one_sacrificed_other_countered(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [first, second] = self.targets[..] else {
            return None;
        };
        let [
            Effect::Choose {
                player: Players::ControllerOf(whose),
                among,
                prompt,
                optional: false,
                hidden: false,
            },
            Effect::If {
                condition: Condition::Is(Objects::Those, Filter::OneOf(chosen)),
                then: Effect::Sequence([Effect::Sacrifice(lost), countered]),
                otherwise: Some(Effect::Sequence([Effect::Sacrifice(lost_else), countered_else])),
            },
        ] = *effects
        else {
            return None;
        };
        let (one, other) = (
            Objects::Target(crate::index::SpecIx::new(0)),
            Objects::Target(crate::index::SpecIx::new(1)),
        );
        let counters = |effect: &Effect, on: Objects| {
            matches!(*effect, Effect::AddCounters {
                objects,
                kind: CounterKind::MinusOne,
                count: Amount::Fixed(1),
            } if objects == on)
        };
        // Each branch puts the counter on the creature that it doesn't sacrifice.
        if whose != BOTH
            || among != BOTH
            || prompt.most != 1
            || *chosen != one
            || (*lost, *lost_else) != (one, other)
            || !counters(countered, other)
            || !counters(countered_else, one)
        {
            return None;
        }
        let theirs = TargetSpec::permanent(Filter::All(&[
            crate::Filter::Types(crate::Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
        ]));
        if first != theirs || second != TargetSpec::creature().controlled_by_target(0) {
            return None;
        }
        self.mentioned[0] = true;
        self.mentioned[1] = true;
        Some(vec![
            "choose two target creatures controlled by the same opponent".to_owned(),
            "that player chooses and sacrifices one of those creatures".to_owned(),
            "put a -1/-1 counter on the other".to_owned(),
        ])
    }

    /// "Sacrifice a land. If you sacrifice an Island this way, ...": what the instruction
    /// before had you sacrifice.
    fn sacrifice_kind_then(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            sacrifice @ Effect::SacrificeChosen {
                player: Players::You,
                count: Amount::Fixed(1),
                ..
            },
            Effect::If {
                condition: Condition::Is(Objects::Sacrificed, filter @ Filter::SubtypeWord(_)),
                then,
                otherwise: None,
            },
        ] = *effects
        else {
            return None;
        };
        let mut clauses = self.effect(&sacrifice);
        let noun = self
            .noun(filter, Kind::Permanent)
            .indefinite(Kind::Permanent);
        let then = self.effect(then).join(". ");
        clauses.push(format!("if you sacrifice {noun} this way, {then}"));
        Some(clauses)
    }

    /// "Tap all creatures blocking target attacking creature. Prevent all combat damage that would
    /// be dealt this turn by that creature and each creature blocking it": two shields, one on the
    /// creature and one that reads its blockers, in one sentence.
    fn tap_blockers_and_prevent(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Tap(tapped),
            Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(first @ Objects::Target(_)),
                prevention: Prevention::All,
                from: None,
                side: PreventSide::By,
                combat_only: true,
                then: None,
            }),
            Effect::Damage(DamageInstruction::PreventDamage {
                to: Recipients::Permanents(blockers),
                prevention: Prevention::All,
                from: None,
                side: PreventSide::By,
                combat_only: true,
                then: None,
            }),
        ] = *effects
        else {
            return None;
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter:
                Filter::All(
                    [
                        Filter::Types(types),
                        Filter::InCombatWith(CombatSide::Blocking, of),
                    ],
                ),
        } = blockers
        else {
            return None;
        };
        if tapped != blockers || **of != first || *types != Types::CREATURE {
            return None;
        }
        Some(vec![
            self.tap(tapped),
            "prevent all combat damage that would be dealt this turn by that creature and each \
             creature blocking it"
                .to_owned(),
        ])
    }

    /// "Tap Rohgahh and all creatures named Kobolds of Kher Keep, then an opponent gains
    /// control of them": the permanents tapped are the ones given away.
    fn tap_and_give_away(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::Tap(tapped),
            Effect::ChooseValue {
                player: Players::You,
                kind: ChosenKind::Opponent,
                among: None,
            },
            Effect::Modify {
                objects,
                modifications: &[Modification::ControlBy(&Players::Chosen)],
                duration: Duration::Indefinite,
            },
        ] = *effects
        else {
            return None;
        };
        let Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::AnyOf([Filter::OneOf(Objects::This), group]),
        } = tapped
        else {
            return None;
        };
        if objects != tapped {
            return None;
        }
        let group = self.every_object(Zone::Battlefield, *group, true);
        Some(vec![
            format!("tap {} and all {group}", self.this_word()),
            "an opponent gains control of them".to_owned(),
        ])
    }

    /// "Destroy this enchantment unless you sacrifice two Islands" and "unless you sacrifice an
    /// Island, sacrifice this creature and it deals 6 damage to you": an offer to pay, and the
    /// penalty if it isn't paid (CR 118.12a).
    fn unless_sacrificing(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::MayPay {
                player: Players::You,
                cost,
            },
            Effect::If {
                condition: Condition::Not(Condition::Did),
                then,
                otherwise: None,
            },
        ] = *effects
        else {
            return None;
        };
        let [
            CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    measure: Measure::Count(count),
                    ..
                },
            ),
        ] = *cost.parts()
        else {
            return None;
        };
        match *then {
            Effect::Destroy {
                objects: Objects::This,
                regeneration: Regeneration::Allowed,
            } if count > 1 => {
                let penalty = self.effect(then).join(". ");
                let paid = self.unless(Players::You, "you", cost);
                Some(vec![format!("{penalty} unless {paid}")])
            }
            Effect::Sequence(
                &[
                    sacrifice @ Effect::Sacrifice(Objects::This),
                    damage @ Effect::DealDamage { .. },
                ],
            ) if count == 1 => {
                let paid = self.unless(Players::You, "you", cost);
                let sacrifice = self.effect(&sacrifice).join(". ");
                let was_it = self.this_is_it;
                self.this_is_it = true;
                let damage = self.effect(&damage).join(". ");
                self.this_is_it = was_it;
                Some(vec![format!("unless {paid}, {sacrifice} and {damage}")])
            }
            _ => None,
        }
    }

    /// "Exile all white creatures. For each creature exiled this way, its controller draws a
    /// card."
    fn cards_for_each_exiled(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            exile @ Effect::Exile(Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(parts),
            }),
            Effect::ForEachPlayer {
                players: Players::EachPlayer,
                effect:
                    &Effect::Draw {
                        player: Players::ThatPlayer,
                        count: Amount::ThoseOf(Players::ThatPlayer),
                    },
                ..
            },
        ] = *effects
        else {
            return None;
        };
        if !parts.contains(&Filter::Types(Types::CREATURE)) {
            return None;
        }
        let mut clauses = self.effect(&exile);
        clauses.push("for each creature exiled this way, its controller draws a card".to_owned());
        Some(clauses)
    }

    /// "You may sacrifice a Forest. If you sacrifice a snow Forest this way, ... If you don't
    /// sacrifice a Forest, ...": one question about the sacrifice, asked both ways.
    fn sacrifice_supertype_or_else(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            may @ Effect::May {
                player: Players::You,
                effect:
                    &Effect::SacrificeChosen {
                        player: Players::You,
                        filter,
                        count: Amount::Fixed(1),
                        other: false,
                        ..
                    },
            },
            Effect::If {
                condition: Condition::Did,
                then:
                    &Effect::If {
                        condition:
                            Condition::Is(Objects::Sacrificed, Filter::Supertypes(Supertypes::SNOW)),
                        then: snow,
                        otherwise: None,
                    },
                otherwise: Some(&Effect::Sequence(&[lost, dealt @ Effect::DealDamage { .. }])),
            },
        ] = *effects
        else {
            return None;
        };
        let mut clauses = self.effect(&may);
        let noun = self.noun(filter, Kind::Permanent).singular(Kind::Permanent);
        let won = self.effect(snow).join(". ");
        clauses.push(format!("if you sacrifice a snow {noun} this way, {won}"));
        let lost = self.effect(&lost).join(". ");
        let was_it = self.this_is_it;
        self.this_is_it = true;
        let dealt = self.effect(&dealt).join(". ");
        self.this_is_it = was_it;
        clauses.push(format!(
            "if you don't sacrifice a {noun}, {lost} and {dealt}"
        ));
        Some(clauses)
    }
}
