//! A spell with gift: the choice between its two casts, and what each cast shows on the stack.

use crate::common::english;
use crate::play::Play;
use vellum_cards::CARDS;
use vellum_cards::names::{
    COUNTERSPELL, GRIZZLY_BEARS, ISLAND, NOCTURNAL_HUNGER, SCRAPSHOOTER, SWAMP,
};
use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{Observation, Seat, TurnStep};
use vellum_scenario::Action::Resolve;
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_session::StopsSetting;
use vellum_session::prompt::ShapeBody;
use vellum_session::protocol::{
    Candidate, Moment, PaidCost, Side, StackItem, ZoneName, player_view,
};

const BASE: Scenario = Scenario::new("gift")
    .at(3, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[SWAMP; 3])
    .battlefield(P1, &[GRIZZLY_BEARS])
    .library(P0, &[SWAMP; 6])
    .library(P1, &[SWAMP; 6]);

/// Arena captions the cast with the gift with the gift's own words and nothing above them, and
/// leaves the gift line out of the other copy (`yL8aHeztXdY 20:15.7`).
#[test]
fn the_choice_captions_the_gift_and_leaves_its_line_out_of_the_other_copy() {
    let mut play = Play::scenario(&BASE.hand(P0, &[NOCTURNAL_HUNGER]));
    let card = play.named(NOCTURNAL_HUNGER, ZoneName::Hand, Side::YOU)[0];
    assert!(play.on(card).is_some(), "the choice opens");
    let decision = play.decision();
    assert_eq!(english(&decision.prompt.subtitle), "Choose options.");
    let ShapeBody::Mode { displays, .. } = &decision.prompt.body else {
        panic!("expected the ways");
    };
    let captions: Vec<Vec<_>> = (displays.iter())
        .map(|way| {
            (way.captions.iter())
                .map(|c| {
                    let gift = c.casting.as_ref().map(|cost| cost.mana.clone());
                    (english(&c.heading), english(&c.name), gift)
                })
                .collect()
        })
        .collect();
    let gift = (String::new(), "Gift".to_owned(), Some("a Food".to_owned()));
    assert_eq!(captions, [vec![], vec![gift]]);
    let texts: Vec<_> = (decision.candidates.iter())
        .filter(|c| matches!(&c.option, Candidate::Cast { slot, .. } if *slot == card))
        .map(|c| c.text.as_deref())
        .collect();
    let rest = "Destroy target creature. If the gift wasn't promised, you lose 2 life.";
    assert_eq!(texts, [Some(rest), None]);
}

/// What both players see of Nocturnal Hunger on the stack, cast with `costs`: the costs paid
/// and the text it shows in place of its printed one.
fn on_the_stack(costs: Castings) -> Vec<(Vec<PaidCost>, Option<String>)> {
    // Grizzly Bears is its only legal target, so nothing asks for one.
    let cast = Action::Cast {
        player: P0,
        card: NOCTURNAL_HUNGER,
        face: FaceIx::FRONT,
        costs,
    };
    // The opponent can counter the spell, so the game stops for them while it is on the stack,
    // before the `Resolve` that follows. `visit` shows the decision open at each action.
    let scenario = BASE
        .hand(P0, &[NOCTURNAL_HUNGER])
        .battlefield(P1, &[GRIZZLY_BEARS, ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(Vec::leak(vec![cast, Resolve]));
    let mut seen = Vec::new();
    vellum_scenario::visit(&CARDS, &scenario, |t, s, _| {
        for viewer in [Seat::P0, Seat::P1] {
            let moment = Moment::Thinking {
                resolving: None,
                decision: None,
            };
            let observed = Observation::new(s, viewer);
            let view = player_view(t, observed, moment, StopsSetting::SMART, &[]);
            if let Some(StackItem::Spell { paid, slot, .. }) = view.stack.last() {
                let object = view.objects.iter().find(|o| o.slot == *slot);
                seen.push((paid.clone(), object.and_then(|o| o.text.clone())));
            }
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(seen.len() >= 2, "the spell is seen on the stack");
    seen
}

#[test]
fn both_players_see_whether_a_spell_s_gift_was_promised() {
    for (paid, text) in on_the_stack(Castings::only(0)) {
        assert_eq!((paid, text), (vec![PaidCost::Gift], None));
    }
    for (paid, text) in on_the_stack(Castings::NONE) {
        assert_eq!(paid, []);
        assert!(
            !text
                .expect("a text without the gift")
                .contains("Gift a Food")
        );
    }
}

#[test]
fn a_gift_of_a_card_is_named_as_the_card_names_it() {
    let face = CARDS
        .get(SCRAPSHOOTER)
        .expect("Scrapshooter is implemented")
        .face(FaceIx::FRONT);
    let gift = vellum_card::render::render_gift(face);
    assert_eq!(gift.as_deref(), Some("a card"));
}
