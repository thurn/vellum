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
            "(Monstrous Vortex) Cast that card without paying its mana cost?",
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

#[test]
fn cancelling_a_target_restores_the_discovered_card_and_hand_choice() {
    use crate::play::Play;
    use vellum_session::protocol::{Candidate, ZoneName};

    let mut play = Play::scenario(&DISCOVER);
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    while !play.decision().prompt.is(Purpose::CastOffer) {
        play.choose(|c| *c == Candidate::Pass);
    }
    let bolt = play.named(names::LIGHTNING_BOLT, ZoneName::Exile, Side::YOU)[0];
    let offer = &play.decision().prompt;
    let ShapeBody::Mode {
        displays, about, ..
    } = &offer.body
    else {
        panic!("expected a cast offer");
    };
    assert_eq!(about, &[bolt]);
    let [cast] = &displays[..] else {
        panic!("only the discovered spell should be clickable");
    };
    let button = cast.button;
    let before = play.prompt();
    play.press(button);
    assert!(play.decision().prompt.is(Purpose::Target));
    assert!(play.decision().cancellable);
    play.view = play.game.cancel().unwrap();
    assert_eq!(play.prompt(), before);
    play.choose(|c| *c == Candidate::Pass);
    assert_eq!(
        play.named(names::LIGHTNING_BOLT, ZoneName::Hand, Side::YOU)
            .len(),
        1
    );
}

#[test]
fn both_seats_see_the_exiles_in_order_before_the_card_goes_to_hand() {
    use vellum_protocol::script::Act;
    use vellum_session::protocol::ZoneName;

    let frames = crate::common::views(&DISCOVER, |_, _, _| {});
    for seat in [0, 1] {
        let shown: Vec<_> = frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Showcase { object } => object.name.as_deref(),
                Act::Fly {
                    from: ZoneName::Exile,
                    object,
                    ..
                } if object.zone == ZoneName::Hand => Some("Hand"),
                _ => None,
            })
            .collect();
        assert_eq!(shown, [names::ISLAND, names::LIGHTNING_BOLT, "Hand"]);
    }
}

/// Cards exiled together stay in exile face up, so neither seat has them held up in the
/// Revealed Cards pile while they are still flying there.
#[test]
fn cards_exiled_from_libraries_together_are_not_held_up() {
    use vellum_protocol::script::Act;
    use vellum_session::protocol::ZoneName;

    const POOL: Scenario = Scenario::new("each player exiles three cards")
        .hand(P0, &[names::KNOWLEDGE_POOL])
        .battlefield(P0, &[names::ISLAND; 6])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::PLAINS; 4])
        .actions(&[ME.casts(names::KNOWLEDGE_POOL), Resolve, Resolve]);
    let frames = crate::common::views(&POOL, |_, _, _| {});
    for seat in [0, 1] {
        let acts: Vec<_> = frames
            .iter()
            .filter_map(|pair| pair[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .map(|step| &step.act)
            .collect();
        let exiled = acts.iter().filter(|act| {
            matches!(act, Act::Fly { from: ZoneName::Library, object, .. }
                if object.zone == ZoneName::Exile)
        });
        assert_eq!(exiled.count(), 6);
        assert!(!acts.iter().any(|act| matches!(act, Act::Showcase { .. })));
    }
}
