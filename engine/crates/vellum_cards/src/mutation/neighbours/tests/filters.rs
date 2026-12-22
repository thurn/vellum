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
