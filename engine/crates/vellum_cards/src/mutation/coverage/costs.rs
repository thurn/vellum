//! Real-card regressions for exact activation costs, cost parts, casting options and free
//! casts under `Seen::ByOracles`.

use super::{
    Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};
use crate::CARDS;

#[test]
fn generated_activation_costs_casting_options_and_free_casts() {
    assert_no_generated_survivors(&[
        ("Miren, the Moaning Well", Kind::ActivatedGeneric),
        ("Miren, the Moaning Well", Kind::CostPart),
        ("Walking Ballista", Kind::CostPart),
        ("Experiment One", Kind::CostPart),
        ("Burn Trail", Kind::CastingOption),
        ("Capsize", Kind::CastingOption),
        ("Rite of the Moth", Kind::CastingOption),
        ("Terminus", Kind::CastingOption),
        ("Kaya's Onslaught", Kind::CastingOption),
        ("Kaya's Onslaught", Kind::FreeCast),
        ("Bloodbraid Elf", Kind::FreeCast),
    ]);
}

#[test]
fn generated_exact_cost_and_option_witnesses_cover_each_node() {
    for (card, kind, node) in [
        (
            "Miren, the Moaning Well",
            Kind::ActivatedGeneric,
            "ability 1, cost",
        ),
        ("Miren, the Moaning Well", Kind::CostPart, "ability 1, cost"),
        ("Walking Ballista", Kind::CostPart, "ability 2, cost"),
        ("Bloodbraid Elf", Kind::FreeCast, "ability 0, step 0"),
        ("Kaya's Onslaught", Kind::FreeCast, "ability 1, step 1"),
        ("Terminus", Kind::CastingOption, "casting option 0"),
    ] {
        let def = CARDS
            .get(card)
            .expect("the regression card has a definition");
        let scenarios: Vec<_> = generated_for(card).collect();
        let baseline = expected(scenarios.clone());
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let mut checked = 0;
        for m in mutants(def)
            .into_iter()
            .filter(|m| m.kind == kind && m.node.contains(node))
        {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {kind:?} survived: {}: {}",
                m.node,
                m.neighbour
            );
            checked += 1;
        }
        assert!(checked > 0, "{card}: no {kind:?} mutant at {node}");
    }
}

/// Ward's price: a spell aimed at the source by a player who can pay it exactly, and by one who
/// is one mana short.
#[test]
fn generated_ward_payments_show_the_exact_price() {
    for card in ["Hoverstone Pilgrim", "Hexbane Tortoise"] {
        assert_no_generated_survivors(&[(card, Kind::ActivatedGeneric)]);
        let def = CARDS.get(card).expect("the card has a definition");
        assert!(
            mutants(def)
                .iter()
                .any(|m| m.kind == Kind::ActivatedGeneric),
            "{card}: ward's generic mana has no mutant"
        );
    }
}

/// "Activate only if you gained life this turn", from the graveyard: enough life gained and
/// exactly the mana the ability costs, and one mana more.
#[test]
fn generated_activations_gain_the_life_their_condition_asks_for() {
    assert_no_generated_survivors(&[("Brackish Trudge", Kind::ActivatedGeneric)]);
}
