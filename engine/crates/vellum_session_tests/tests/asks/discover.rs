//! The offer to cast the card a player discovers, whose second answer is "Hand", beside a
//! cascade's, whose second answer is "Decline".

use super::*;
use vellum_cards::names;
use vellum_scenario::prelude::{DecisionKind, ME, P0, P1, Pick, Resolve, Scenario, Zone};

/// Colossal Dreadmaw triggers Monstrous Vortex, which exiles a land and then Lightning Bolt.
const DISCOVER: Scenario = Scenario::new("a discovered card goes to the hand uncast")
    .hand(P0, &[names::COLOSSAL_DREADMAW])
    .battlefield(
        P0,
        &[
            names::MONSTROUS_VORTEX,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    )
    .library(P0, &[names::ISLAND, names::LIGHTNING_BOLT, names::PLAINS])
    .library(P1, &[names::PLAINS])
    .actions(&[
        ME.casts(names::COLOSSAL_DREADMAW),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, names::LIGHTNING_BOLT, 1),
    ]);

/// Shardless Agent's cascade exiles a land and then Lightning Bolt.
const CASCADE: Scenario = Scenario::new("a cascade's card is declined")
    .hand(P0, &[names::SHARDLESS_AGENT])
    .battlefield(P0, &[names::FOREST, names::ISLAND, names::ISLAND])
    .library(P0, &[names::ISLAND, names::LIGHTNING_BOLT, names::PLAINS])
    .library(P1, &[names::PLAINS])
    .actions(&[
        ME.casts(names::SHARDLESS_AGENT),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, names::LIGHTNING_BOLT, 0),
    ]);

/// The title, the subtitle and the words of the two answers of the one cast `scenario` offers.
fn offered(scenario: &Scenario) -> [String; 4] {
    let offers: Vec<_> = asked_in(std::slice::from_ref(scenario))
        .into_iter()
        .filter(|(decision, ..)| decision.prompt.is(Purpose::CastOffer))
        .collect();
    let [(decision, ..)] = &offers[..] else {
        panic!("{} casts offered", offers.len());
    };
    let view = &decision.prompt;
    [
        english(&view.title),
        english(&view.subtitle),
        english(&view.words.confirm),
        english(&view.words.decline),
    ]
}

#[test]
fn a_discovered_card_is_cast_or_put_into_the_hand() {
    // `92KeSu_ByBg` 23:32.5.
    assert_eq!(
        offered(&DISCOVER),
        [
            "Select Card to Cast",
            "Cast that card without paying its mana cost?",
            "Cast",
            "Hand"
        ]
    );
}

#[test]
fn a_cascade_is_declined() {
    assert_eq!(
        offered(&CASCADE),
        ["Select Card to Cast", "Cast that card?", "Cast", "Decline"]
    );
}
