//! Regression tests for filter and amount mutations in conditions, costs, search,
//! sacrifice, dig, prevention, player targets, and counted reference sets.

use vellum_card::{Ability, Amount, Behavior, Effect, Face, Filter, Objects, Players};

use super::super::{mutants, unmutated, with_face};
use super::card;

fn filter_or_amount_unmutated(def: &'static vellum_card::CardDef) -> Vec<String> {
    unmutated(def)
        .into_iter()
        .filter(|line| line.contains("Filter::") || line.contains("Amount::"))
        .collect()
}

#[test]
fn condition_inner_amounts_and_filters_are_mutated() {
    for name in ["Dark Depths", "Flow State"] {
        let def = card(name);
        let missing = filter_or_amount_unmutated(def);
        assert!(missing.is_empty(), "{name}: {missing:?}");
    }
    let dandan = filter_or_amount_unmutated(card("Dandân"));
    assert!(
        !dandan.iter().any(|line| line.starts_with("ability 1")),
        "Dandân ability 1: {dandan:?}"
    );
}

#[test]
fn cost_chosen_filters_are_mutated() {
    for name in ["Smuggler's Copter", "Springleaf Drum"] {
        let def = card(name);
        let missing = filter_or_amount_unmutated(def);
        assert!(missing.is_empty(), "{name}: {missing:?}");
    }
}

#[test]
fn search_sacrifice_dig_and_prevention_filters_are_mutated() {
    for name in [
        "Cultivate",
        "Cruel Edict",
        "Narset, Parter of Veils",
        "Circle of Protection: Red",
    ] {
        let def = card(name);
        let missing = filter_or_amount_unmutated(def);
        assert!(missing.is_empty(), "{name}: {missing:?}");
    }
    let once = filter_or_amount_unmutated(card("Once Upon a Time"));
    assert!(
        !once.iter().any(|line| line.starts_with("ability 0")),
        "Once Upon a Time ability 0: {once:?}"
    );
}

#[test]
fn player_target_whose_filter_is_mutated() {
    let def = card("Duress");
    let missing = filter_or_amount_unmutated(def);
    assert!(missing.is_empty(), "{missing:?}");
    assert!(mutants(def).iter().any(|m| {
        m.def.front().abilities[0]
            .targets()
            .first()
            .is_some_and(|spec| matches!(spec.filter, Filter::Whose(Players::You)))
    }));
}

#[test]
fn library_top_count_and_reference_count_are_mutated() {
    const ABILITIES: &[Ability] = &[Ability::spell().effect(&Effect::GainLife {
        player: Players::You,
        amount: Amount::Count(&Objects::ExiledWithThis),
    })];
    let crusher = filter_or_amount_unmutated(card("Countryside Crusher"));
    assert!(
        !crusher.iter().any(|line| line.contains("Amount::")),
        "Countryside Crusher: {crusher:?}"
    );

    let base = card("Dark Ritual");
    let synthetic = with_face(
        base,
        0,
        Face {
            abilities: ABILITIES,
            ..base.faces[0]
        },
    );
    let missing = filter_or_amount_unmutated(synthetic);
    assert!(missing.is_empty(), "{missing:?}");
    assert!(mutants(synthetic).iter().any(|m| matches!(
        m.def.front().abilities[0].body(),
        Behavior::Data(Effect::GainLife {
            amount: Amount::Count(Objects::All { .. }),
            ..
        })
    )));
}

#[test]
fn remaining_filter_variants_and_token_mana_filters_are_mutated() {
    for name in [
        "Dead Reveler",
        "Aven Warhawk",
        "Mycoloth",
        "Argothian Opportunist",
        "Eldrazi Temple",
        "Floodfarm Verge",
        "Cavern of Souls",
        "Juggernaut",
        "Treetop Rangers",
        "Bloodbraid Elf",
        "A Little Chat",
    ] {
        let def = card(name);
        let missing: Vec<String> = unmutated(def)
            .into_iter()
            .filter(|line| line.contains("Filter::"))
            .collect();
        assert!(missing.is_empty(), "{name}: {missing:?}");
    }
}

#[test]
fn emerge_changes_which_permanent_can_be_sacrificed() {
    use vellum_card::{CostAction, CostPart, Measure};
    let def = card("Crabomination");
    let original = def.front().casting[0].parts();
    let mut changed = false;
    for m in mutants(def) {
        let [option] = m.def.front().casting else {
            continue;
        };
        let parts = option.parts();
        if parts != original {
            let [CostPart::Chosen(CostAction::Sacrifice, chosen)] = parts else {
                panic!("emerge must sacrifice a permanent")
            };
            assert_eq!(chosen.measure, Measure::Count(1));
            changed = true;
        }
    }
    assert!(changed);
}

#[test]
fn casting_conditions_change_one_term_or_one_operand_at_a_time() {
    use vellum_card::{CastingOption, Comparison, Condition, Span, Tally};

    let stand = card("Defiant Stand");
    let Some(Condition::All([during, attacked])) = stand.front().cast_condition else {
        panic!("expected two casting restrictions");
    };
    let changes = mutants(stand);
    assert!(changes.iter().any(|m| matches!(m.def.front().cast_condition,
        Some(Condition::All([Condition::Not(time), rest])) if *time == during && rest == attacked
    )));
    assert!(
        changes
            .iter()
            .any(|m| m.def.front().cast_condition == Some(during))
    );
    assert!(
        !changes
            .iter()
            .any(|m| m.def.front().cast_condition == Some(attacked))
    );
    let retainers = card("Hewed Stone Retainers");
    assert!(mutants(retainers).iter().any(|m| matches!(
        m.def.front().cast_condition,
        Some(Condition::Compare(
            Amount::Tally(Players::You, Tally::SpellsCast, Span::LastTurn),
            Comparison::AtLeast,
            Amount::Fixed(1)
        ))
    )));
    let snuff = card("Snuff Out");
    assert!(mutants(snuff).iter().any(|m| matches!(
        m.def.front().casting,
        [CastingOption::Alternative {
            condition: Some(Condition::Compare(
                Amount::Count(_),
                Comparison::AtLeast,
                Amount::Fixed(2)
            )),
            parts: [vellum_card::CostPart::Life(4)],
            ..
        }]
    )));
    for def in [stand, retainers, snuff] {
        let gaps = unmutated(def);
        assert!(
            !gaps
                .iter()
                .any(|line| line.contains("Condition::") || line.contains("Amount::")),
            "{}: {gaps:?}",
            def.name
        );
    }
}

#[test]
fn replacement_damage_source_and_counters_filters_are_mutated() {
    use vellum_card::{CounterKind, DamageMatch, Replaced, Replacement, Rewrite, Types};
    const DAMAGE_MATCH: DamageMatch = DamageMatch {
        source: Filter::Whose(&Players::You),
        to: None,
        combat: None,
    };
    const DAMAGE_REP: Replacement = Replacement {
        replaces: Replaced::Damage(&DAMAGE_MATCH),
        rewrite: Rewrite::Multiply(2),
    };
    const COUNTERS_FILTER: Filter =
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);
    const COUNTERS_REP: Replacement = Replacement {
        replaces: Replaced::Counters {
            objects: &COUNTERS_FILTER,
            kind: Some(CounterKind::PlusOne),
            only_effects: false,
            by: None,
            players: None,
        },
        rewrite: Rewrite::Multiply(2),
    };
    const ABILITIES: &[Ability] = &[
        Ability::replacing(&DAMAGE_REP),
        Ability::replacing(&COUNTERS_REP),
    ];

    let base = card("Grizzly Bears");
    let synthetic = with_face(
        base,
        0,
        Face {
            abilities: ABILITIES,
            ..base.faces[0]
        },
    );
    let missing = unmutated(synthetic);
    assert!(missing.is_empty(), "{missing:?}");
    assert!(mutants(synthetic).iter().any(|m| {
        m.def.front().abilities[0].replacement().is_some_and(|r| {
            matches!(
                r.replaces,
                Replaced::Damage(d) if matches!(d.source, Filter::Whose(Players::EachOpponent))
            )
        })
    }));
    assert!(mutants(synthetic).iter().any(|m| {
        m.def.front().abilities[1].replacement().is_some_and(|r| {
            matches!(
                r.replaces,
                Replaced::Counters {
                    objects: Filter::All([Filter::Types(t), Filter::Whose(Players::You)]),
                    ..
                } if *t == Types::ARTIFACT
            )
        })
    }));
}

#[test]
fn mana_change_tapped_filter_is_mutated() {
    use vellum_card::{Added, ManaChange, Tapped, Types};
    const CHANGE: ManaChange = ManaChange::Adds {
        tapped: Tapped::Your(Filter::Types(Types::LAND)),
        added: Added::TypeProduced,
        produced: None,
    };
    const ABILITIES: &[Ability] = &[Ability::mana_change(&CHANGE)];

    let base = card("Grizzly Bears");
    let synthetic = with_face(
        base,
        0,
        Face {
            abilities: ABILITIES,
            ..base.faces[0]
        },
    );
    let missing = unmutated(synthetic);
    assert!(missing.is_empty(), "{missing:?}");
    assert!(mutants(synthetic).iter().any(|m| {
        m.def.front().abilities[0].changes_mana().is_some_and(|c| {
            matches!(
                c,
                ManaChange::Adds {
                    tapped: Tapped::Your(Filter::Types(t)),
                    ..
                } if *t == Types::CREATURE
            )
        })
    }));
}

#[test]
fn ingest_that_player_in_library_top_is_mutated() {
    const ABILITIES: &[Ability] = &[Ability::INGEST];
    let base = card("Grizzly Bears");
    let synthetic = with_face(
        base,
        0,
        Face {
            abilities: ABILITIES,
            ..base.faces[0]
        },
    );
    let missing = unmutated(synthetic);
    assert!(missing.is_empty(), "{missing:?}");
    assert!(mutants(synthetic).iter().any(|m| {
        matches!(
            m.def.front().abilities[0].body(),
            Behavior::Data(Effect::Exile(Objects::LibraryTop {
                players: Players::EachOther(Players::ThatPlayer),
                ..
            }))
        )
    }));
}

#[test]
fn divided_counters_and_targets_filter_mutate_in_scope_only() {
    use vellum_card::{
        CounterKind, DividedTotal, Recipients, SpecIx, TargetKind, TargetSpec, Trigger, Types, Zone,
    };
    const TARGET_CREATURE_YOU_CONTROL: TargetSpec = TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    )
    .range(1, 2);
    const DISTRIBUTE: Effect = Effect::AddCounters {
        objects: Objects::Target(SpecIx::new(0)),
        kind: CounterKind::PlusOne,
        count: Amount::Divided {
            spec: SpecIx::new(0),
            total: DividedTotal::Fixed(2),
        },
    };
    const TRIGGER_TARGETS_THIS: Trigger = Trigger::casts(
        Players::You,
        Filter::Targets {
            what: &Recipients::Permanents(Objects::This),
            only: false,
        },
    );
    const GAIN_LIFE: Effect = Effect::GainLife {
        player: Players::You,
        amount: Amount::Fixed(1),
    };
    const CREATURE_ABILITIES: &[Ability] = &[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TARGET_CREATURE_YOU_CONTROL)
            .effect(&DISTRIBUTE),
        Ability::triggered(&TRIGGER_TARGETS_THIS).effect(&GAIN_LIFE),
    ];
    const SPELL_ABILITIES: &[Ability] = &[Ability::spell()
        .target(&TARGET_CREATURE_YOU_CONTROL)
        .effect(&DISTRIBUTE)];
    let bear = card("Grizzly Bears");
    let creature = with_face(
        bear,
        0,
        Face {
            abilities: CREATURE_ABILITIES,
            ..bear.faces[0]
        },
    );
    let missing = unmutated(creature);
    assert!(missing.is_empty(), "creature: {missing:?}");
    assert!(mutants(creature).iter().any(|m| {
        matches!(
            m.def.front().abilities[0].body(),
            Behavior::Data(Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(2),
                ..
            })
        )
    }));
    // On a non-Aura creature with no targets on ability 1, `Objects::AttachedTo` and
    // out-of-scope `Objects::Target` must not be emitted; `Objects::This` falls back to
    // `Objects::All` creatures.
    assert!(mutants(creature).iter().any(|m| {
        m.def.front().abilities[1].trigger().is_some_and(|t| {
            matches!(
                t.subject,
                vellum_card::Subject::A(Filter::Targets {
                    what: Recipients::Permanents(Objects::All {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(ty),
                    }),
                    ..
                }) if *ty == Types::CREATURE
            )
        })
    }));
    assert!(mutants(creature).iter().all(|m| m.def.check().is_ok()));

    // On a spell, divided counters still substitutes `Objects::Target(0)` with a valid
    // fixed-count mutant rather than leaving `Objects::Target` unmutated.
    let ritual = card("Dark Ritual");
    let spell = with_face(
        ritual,
        0,
        Face {
            abilities: SPELL_ABILITIES,
            ..ritual.faces[0]
        },
    );
    let spell_missing = unmutated(spell);
    assert!(spell_missing.is_empty(), "spell: {spell_missing:?}");
    assert!(mutants(spell).iter().any(|m| {
        matches!(
            m.def.front().abilities[0].body(),
            Behavior::Data(Effect::AddCounters {
                objects: Objects::This,
                count: Amount::Fixed(2),
                ..
            })
        )
    }));
}

#[test]
fn encore_attacks_player_if_able_mutates_those() {
    let bear = card("Grizzly Bears");
    let encore_steps = Ability::encore_steps(1);
    let encore_seq = vellum_card::Effect::Sequence(Box::leak(Box::new(encore_steps)));
    let encore_body = Box::leak(Box::new(vellum_card::Effect::ForEachPlayer {
        players: Players::EachOpponent,
        starting_with_you: false,
        effect: Box::leak(Box::new(encore_seq)),
    }));
    let encore_abilities: &'static [Ability] = Box::leak(Box::new([
        Ability::encore(vellum_card::mana("{3}{B}"), encore_body),
        Ability::encore_sacrifice(),
    ]));
    let encore_card = with_face(
        bear,
        0,
        Face {
            abilities: encore_abilities,
            ..bear.faces[0]
        },
    );
    let encore_missing = unmutated(encore_card);
    assert!(
        !encore_missing.iter().any(|l| l.ends_with("Objects::Those")),
        "encore: {encore_missing:?}"
    );
    assert!(mutants(encore_card).iter().any(|m| {
        matches!(
            m.def.front().abilities[0].body(),
            Behavior::Data(Effect::ForEachPlayer {
                effect: Effect::Sequence([_, _, Effect::ChangeRule { rule, .. }, _]),
                ..
            }) if matches!(
                rule.what,
                vellum_card::Governed::AttacksPlayerIfAble(o) if o != Objects::Those
            )
        )
    }));
}
