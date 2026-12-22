//! Only a failed action or a different final position distinguishes a mutant here.

use vellum_card::CounterKind;
use vellum_scenario::{Action, Assertion, outcome};

use super::{
    CARDS, Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};
use crate::names;

#[test]
fn generated_condition_boundaries() {
    let split = generated_for("Afflicted Deserter")
        .find(|play| play.setup.seats == 3)
        .expect("two players can each cast one spell while a third player watches");
    outcome(&CARDS, split).unwrap();

    assert_no_generated_survivors(&[
        ("Resplendent Angel", Kind::TriggerCondition),
        ("Silversmote Ghoul", Kind::TriggerCondition),
        ("Gluttonous Slug", Kind::TriggerCondition),
        ("Afflicted Deserter", Kind::TriggerCondition),
        ("Bristlepack Sentry", Kind::AbilityCondition),
        ("Heidar, Rimewind Master", Kind::AbilityCondition),
    ]);
}

#[test]
fn generated_condition_inputs_change_oracle_observations() {
    for (card, spell, changes) in [
        (
            "Resplendent Angel",
            names::SWORDS_TO_PLOWSHARES,
            [
                "Amount::Fixed(4)",
                "Amount::Fixed(6)",
                "Players::EachOpponent",
            ],
        ),
        (
            "Gluttonous Slug",
            names::DIMINISH,
            [
                "drop condition 0",
                "drop condition 1",
                "condition 0 Objects::This",
            ],
        ),
    ] {
        let def = CARDS.get(card).unwrap();
        let plays = generated_for(card).filter(|s| {
            s.actions
                .iter()
                .any(|a| matches!(a, Action::Cast {card, ..} if *card == spell))
        });
        let baseline = expected(plays.collect());
        let neighbours = mutants(def);
        for change in changes {
            let mutant = neighbours
                .iter()
                .find(|m| m.kind == Kind::TriggerCondition && m.neighbour == change)
                .unwrap();
            assert!(
                killed_as(mutant.def, &baseline, Seen::ByOracles),
                "{card}: {change}"
            );
        }
    }
}

#[test]
fn generated_evolve_rechecks_size_on_resolution() {
    let card = "Gluttonous Slug";
    let mut outcomes = [false; 2];
    for play in generated_for(card) {
        let casts = |spell| {
            play.actions
                .iter()
                .any(|a| matches!(a, Action::Cast {card, ..} if *card == spell))
        };
        if !casts(names::DIMINISH)
            || !casts(crate::props::VANILLA.card)
            || play.setup.players[0]
                .permanents
                .iter()
                .any(|p| p.card == card && p.counters.is_some())
        {
            continue;
        }
        let responded = casts(names::GIANT_GROWTH);
        let snapshot = outcome(&CARDS, play).unwrap();
        let grew = snapshot.iter().any(|a| {
            matches!(
                a,
                Assertion::Counters {
                    card: name,
                    kind: CounterKind::PlusOne,
                    count: 1,
                    ..
                } if *name == card
            )
        });
        assert_eq!(grew, !responded, "{}", play.name);
        outcomes[usize::from(responded)] = true;
    }
    assert_eq!(outcomes, [true, true]);
}
