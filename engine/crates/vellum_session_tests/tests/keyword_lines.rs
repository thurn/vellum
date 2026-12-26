//! The line of a card's text that offers a way to cast it: left out of the other copies in the
//! choice of how to cast, and out of the text of a spell cast another way.

use crate::common::english;
use crate::play::Play;
use vellum_cards::CARDS;
use vellum_cards::names::{
    A_LITTLE_CHAT, COUNTERSPELL, GRIZZLY_BEARS, ISLAND, NIGHT_CLUBBER, SWAMP, THIEVING_SKYDIVER,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{Observation, TurnStep};
use vellum_scenario::Action::Resolve;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::protocol::{Candidate, Moment, Side, StackItem, ZoneName, player_view};

const BASE: Scenario = Scenario::new("keyword lines")
    .at(3, P0, TurnStep::PrecombatMain)
    .library(P0, &[SWAMP; 6])
    .library(P1, &[SWAMP; 6]);

/// The line under the title of the choice that a click on `card` opens, and the text of each way
/// where it differs from the printed one.
fn choice(scenario: &Scenario, card: &str) -> (String, Vec<Option<String>>) {
    let mut play = Play::scenario(scenario);
    let slot = play.named(card, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(slot).is_some(), "the choice opens");
    let decision = play.decision();
    let texts = (decision.candidates.iter())
        .filter(|c| matches!(c.option, Candidate::Cast { .. }))
        .map(|c| c.text.clone())
        .collect();
    (english(&decision.prompt.subtitle), texts)
}

/// Dig Up the Body in Arena (`pKgGyMU878o 33:19.9`).
#[test]
fn the_plain_copy_of_a_casualty_spell_leaves_casualty_out() {
    let scenario = BASE
        .hand(P0, &[A_LITTLE_CHAT])
        .battlefield(P0, &[ISLAND, ISLAND, GRIZZLY_BEARS]);
    let (subtitle, texts) = choice(&scenario, A_LITTLE_CHAT);
    assert_eq!(subtitle, "Choose options.");
    let rest = "Look at the top two cards of your library. Put one of them into your hand and the \
                other on the bottom of your library.";
    assert_eq!(texts, [Some(rest.to_owned()), None]);
}

/// Night Clubber in Arena (`pKgGyMU878o 26:36.6`).
#[test]
fn the_plain_copy_of_a_blitz_creature_leaves_blitz_out() {
    let scenario = BASE.hand(P0, &[NIGHT_CLUBBER]).battlefield(P0, &[SWAMP; 3]);
    let (subtitle, texts) = choice(&scenario, NIGHT_CLUBBER);
    assert_eq!(subtitle, "Click an option below to select it.");
    let rest = "When this creature enters, creatures your opponents control get -1/-1 until end of \
                turn.";
    assert_eq!(texts, [Some(rest.to_owned()), None]);
}

/// Sowing Mycospawn in Arena (`FHDdnadkX70 10:58.8`): the line that says what a kicked spell does
/// stays on both copies.
#[test]
fn the_plain_copy_of_a_kicker_spell_keeps_what_kicking_it_does() {
    let scenario = BASE
        .hand(P0, &[THIEVING_SKYDIVER])
        .battlefield(P0, &[ISLAND; 4]);
    let (_, texts) = choice(&scenario, THIEVING_SKYDIVER);
    let [Some(plain), None] = &texts[..] else {
        panic!("expected one text of its own: {texts:?}");
    };
    assert!(
        !plain.lines().any(|line| line.starts_with("Kicker")),
        "{plain}"
    );
    assert!(plain.contains("if it was kicked"), "{plain}");
}

/// Both players' text of Night Clubber on the stack, cast with `costs`, where it differs from the
/// printed one.
fn on_the_stack(costs: Castings) -> Vec<Option<String>> {
    let cast = Action::Cast {
        player: P0,
        card: NIGHT_CLUBBER,
        face: FaceIx::FRONT,
        costs,
    };
    // The opponent can counter the spell, so the game stops while it is on the stack.
    let scenario = BASE
        .hand(P0, &[NIGHT_CLUBBER])
        .battlefield(P0, &[SWAMP; 3])
        .battlefield(P1, &[ISLAND; 2])
        .hand(P1, &[COUNTERSPELL])
        .actions(Vec::leak(vec![cast, Resolve]));
    let mut seen = Vec::new();
    vellum_scenario::visit(&CARDS, &scenario, |t, s, _| {
        for viewer in [P0, P1] {
            let moment = Moment::Thinking {
                resolving: None,
                decision: None,
            };
            let observed = Observation::new(s, viewer);
            let view = player_view(t, observed, moment, StopsSetting::SMART, &[]);
            if let Some(StackItem::Spell { slot, .. }) = view.stack.last() {
                let object = view.objects.iter().find(|object| object.slot == *slot);
                seen.push(object.and_then(|object| object.text.clone()));
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(seen.len() >= 2, "the spell is seen on the stack");
    seen
}

/// Arena dims the blitz line of a Night Clubber cast for its mana cost (`pKgGyMU878o 26:38.1`),
/// so both players see how it was cast.
#[test]
fn a_spell_on_the_stack_leaves_out_the_way_it_was_not_cast() {
    for text in on_the_stack(Castings::only(0)) {
        assert_eq!(text, None);
    }
    for text in on_the_stack(Castings::NONE) {
        assert!(!text.expect("a text without blitz").contains("Blitz"));
    }
}

/// The ability that copies the spell says "Casualty 1" on the stack (`pKgGyMU878o 33:28.0`), not
/// the copying in words made for a card that has no keyword for it.
#[test]
fn the_ability_that_casualty_triggers_says_its_keyword() {
    let cast = Action::Cast {
        player: P0,
        card: A_LITTLE_CHAT,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };
    let scenario = BASE
        .hand(P0, &[A_LITTLE_CHAT])
        .battlefield(P0, &[ISLAND, ISLAND, GRIZZLY_BEARS])
        .battlefield(P1, &[ISLAND; 2])
        .hand(P1, &[COUNTERSPELL])
        .actions(Vec::leak(vec![cast, Resolve]));
    let mut said = Vec::new();
    vellum_scenario::visit(&CARDS, &scenario, |t, s, _| {
        let moment = Moment::Thinking {
            resolving: None,
            decision: None,
        };
        let observed = Observation::new(s, P1);
        let view = player_view(t, observed, moment, StopsSetting::SMART, &[]);
        if let Some(StackItem::Ability { text, .. }) = view.stack.last() {
            said.push(text.clone());
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(!said.is_empty(), "the ability is seen on the stack");
    for text in said {
        assert_eq!(text.as_deref(), Some("Casualty 1"));
    }
}
