//! A cost that collects evidence: the badge of a card that has one, the choice between a spell's
//! two casts, and the pick of the cards.

use crate::common::english;
use crate::play::Play;
use vellum_cards::names::{
    BITE_DOWN_ON_CRIME, BRAINSTORM, COUNTERSPELL, FORENSIC_RESEARCHER, FOREST, GRIZZLY_BEARS,
    HILL_GIANT, ISLAND, STOCK_UP,
};
use vellum_engine::{Observation, Seat, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::prompt::{ButtonId, ShapeBody};
use vellum_session::protocol::{
    Candidate, CastingName, EvidenceView, Moment, Side, ZoneName, player_view,
};

const BASE: Scenario = Scenario::new("evidence")
    .at(3, P0, TurnStep::PrecombatMain)
    .hand(P0, &[BITE_DOWN_ON_CRIME])
    .battlefield(
        P0,
        &[
            FORENSIC_RESEARCHER,
            GRIZZLY_BEARS,
            FOREST,
            FOREST,
            FOREST,
            FOREST,
        ],
    )
    .battlefield(P1, &[HILL_GIANT])
    .library(P0, &[FOREST; 6])
    .library(P1, &[FOREST; 6]);

/// The evidence that `viewer` sees on Bite Down on Crime and Forensic Researcher.
fn seen(scenario: &Scenario, viewer: Seat) -> [Option<EvidenceView>; 2] {
    let (table, mut state) = vellum_scenario::position(&vellum_cards::CARDS, scenario).unwrap();
    vellum_engine::rederive(&mut state, &table).unwrap();
    let observed = Observation::new(&state, viewer);
    let view = player_view(&table, observed, Moment::Playing, StopsSetting::SMART, &[]);
    [BITE_DOWN_ON_CRIME, FORENSIC_RESEARCHER].map(|name| {
        (view.objects.iter())
            .find(|object| object.name.as_deref() == Some(name))
            .and_then(|object| object.evidence)
    })
}

/// Only the player who could pay sees the graveyard's total over what each card needs, and a
/// graveyard of lands comes to 0.
#[test]
fn a_card_that_collects_evidence_counts_its_players_graveyard_for_that_player() {
    let evidence = |total| [6, 3].map(|need| Some(EvidenceView { total, need }));
    let seven = BASE.graveyard(P0, &[STOCK_UP, HILL_GIANT, ISLAND]);
    assert_eq!(seen(&seven, P0), evidence(7));
    assert_eq!(seen(&seven, P1), [None; 2]);
    assert_eq!(seen(&BASE.graveyard(P0, &[ISLAND; 3]), P0), evidence(0));
}

/// The plain cast leaves out the line that offers evidence, and the other shows the cost it
/// reduces and the badge. Nothing is written over either.
#[test]
fn the_choice_shows_each_cast_with_its_own_text_and_cost() {
    let mut play = Play::scenario(&BASE.graveyard(P0, &[STOCK_UP, HILL_GIANT]));
    let card = play.named(BITE_DOWN_ON_CRIME, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(card).is_some(), "the choice opens");
    let decision = play.decision();
    let ShapeBody::Mode { displays, .. } = &decision.prompt.body else {
        panic!("expected the ways");
    };
    assert_eq!(english(&decision.prompt.subtitle), "Choose options.");
    assert!(displays.iter().all(|way| way.captions.is_empty()));
    let badges: Vec<_> = displays.iter().map(|way| way.evidence).collect();
    assert_eq!(badges, [None, Some(EvidenceView { total: 7, need: 6 })]);
    let offered: Vec<_> = (decision.candidates.iter())
        .filter_map(|candidate| match &candidate.option {
            Candidate::Cast { casting_costs, .. } => Some((candidate, casting_costs)),
            _ => None,
        })
        .collect();
    let [(plain, no_costs), (collects, costs)] = offered[..] else {
        panic!("expected two casts");
    };
    let text = plain.text.as_deref().expect("a text of its own");
    assert!(!text.contains("you may collect evidence"), "{text}");
    assert!(text.contains("+2/+0"), "{text}");
    assert_eq!((no_costs.len(), collects.text.as_deref()), (0, None));
    assert_eq!(costs[0].kind, CastingName::Evidence);
    assert_eq!(costs[0].mana, "{1}{G}");
}

/// What the confirm button of the open prompt says, and whether it can be pressed.
fn submit(play: &Play) -> (String, bool) {
    let buttons = &play.decision().prompt.buttons;
    let confirm = (buttons.iter()).find(|button| button.id == ButtonId::Confirm);
    let confirm = confirm.expect("a confirm button");
    (english(&confirm.label), confirm.enabled)
}

/// The pick says Arena's sentence, and Submit counts mana value, not cards.
#[test]
fn the_pick_counts_the_total_mana_value_on_its_button() {
    let mut play = Play::scenario(&BASE.graveyard(P0, &[BRAINSTORM, COUNTERSPELL, STOCK_UP]));
    let researcher = play.named(FORENSIC_RESEARCHER, ZoneName::Battlefield, Side::YOU)[0];
    play.follow(|candidate| {
        matches!(candidate, Candidate::Activate { slot, ability: 1, .. } if *slot == researcher)
    });
    let giant = play.named(HILL_GIANT, ZoneName::Battlefield, Side::OPPONENT)[0];
    if play.on(giant).is_some() {
        play.press(ButtonId::Confirm);
    }
    let prompt = &play.decision().prompt;
    assert_eq!(english(&prompt.title), "Choose Cards");
    assert_eq!(
        english(&prompt.subtitle),
        "Exile any number of cards with total mana value 3 or greater."
    );
    assert_eq!(submit(&play), ("Submit 0".to_owned(), false));
    for (name, label, enabled) in [
        (BRAINSTORM, "Submit 1", false),
        (COUNTERSPELL, "Submit 3", true),
    ] {
        let card = play.named(name, ZoneName::Graveyard, Side::YOU)[0];
        play.on(card);
        assert_eq!(submit(&play), (label.to_owned(), enabled));
    }
}
