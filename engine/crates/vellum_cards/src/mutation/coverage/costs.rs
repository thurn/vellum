//! Real-card regressions for exact activation costs, cost parts, casting options and free
//! casts under `Seen::ByOracles`.

use super::{
    Kind, Seen, assert_no_generated_survivors, expected, generated_for, killed_as, mutants,
};
use crate::CARDS;
use crate::mutation::neighbours::unmutated;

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

/// Ninjutsu's cost and effect. The unblocked attacker is back in its owner's hand, so dropping
/// that part is noticed. The reveal of the card, and whose control it enters under, have no
/// neighbour a player could tell apart: announcing the activation reveals the card, and its
/// owner is the only player who can activate it.
#[test]
fn generated_ninjutsu_shows_the_attacker_it_returned() {
    let card = "Kaito, Bane of Nightmares";
    let def = CARDS.get(card).expect("the card has a definition");
    assert!(def.front().abilities[0].is_ninjutsu());
    let made: Vec<_> = mutants(def)
        .into_iter()
        .filter(|m| m.node.starts_with("ability 0"))
        .collect();
    assert!(!made.iter().any(|m| m.kind == Kind::PutController));
    let dropped: Vec<_> = (made.iter())
        .filter(|m| m.kind == Kind::CostPart && m.neighbour.starts_with("drop"))
        .map(|m| m.neighbour.as_str())
        .collect();
    assert_eq!(dropped, ["drop part 1"]);
    let baseline = expected(generated_for(card).collect());
    for m in made.iter().filter(|m| m.kind == Kind::CostPart) {
        assert!(
            killed_as(m.def, &baseline, Seen::ByOracles),
            "{card}: survived: {}: {}",
            m.node,
            m.neighbour
        );
    }
    assert!(unmutated(def).iter().all(|line| !line.contains("CostPart")));
}

/// "{T}, Tap an untapped creature you control: Add one mana of any color." and "{3}, {T}": the
/// source starts tapped, with everything else the cost takes in play.
#[test]
fn generated_costs_with_two_parts_need_an_untapped_source() {
    assert_no_generated_survivors(&[
        ("Springleaf Drum", Kind::CostPart),
        ("Dragonbroods' Relic", Kind::CostPart),
    ]);
}

/// The front face of a card with several faces has its name on the card alone. An opening that
/// read it from the face activated an ability of a permanent named "", so none of them ran.
#[test]
fn generated_activations_name_the_front_face_of_a_card() {
    assert_no_generated_survivors(&[
        ("Dirgur Island Dragon", Kind::ActivatedGeneric),
        ("Ulvenwald Captive", Kind::ActivatedGeneric),
    ]);
}

/// A static ability grants a mana ability only with {T}, so the neighbour of that cost is the
/// same cost with a price added, and a spell that only the granted mana pays for shows it.
#[test]
fn generated_granted_mana_costs_nothing_more_than_a_tap() {
    let card = "Cryptolith Rite";
    let def = CARDS.get(card).expect("the card has a definition");
    assert!(mutants(def).iter().any(|m| m.kind == Kind::CostPart
        && m.node == "granted ability 0, cost"
        && m.neighbour == "generic 1 added"));
    assert_no_generated_survivors(&[(card, Kind::CostPart)]);
    assert_eq!(unmutated(def), Vec::<String>::new());
}
