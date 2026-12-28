//! What each player sees of the cards outside the game while a player searches "your library
//! and/or outside the game" ([CR 400.11b]): the searcher's view holds each of them, because the
//! prompt's tray draws a card only if the view has it, and an opponent's view names none before
//! they are revealed.
//!
//! [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b

use vellum_cards::{CARDS, names};
use vellum_engine::card::Purpose;
use vellum_engine::{Opt, Scratch, Seat, observe};
use vellum_scenario::prelude::{Player, Resolve};
use vellum_scenario::{P0, P1, Scenario};
use vellum_session::protocol::{Moment, ObjectId, player_view};
use vellum_session::{DecisionId, SessionId, StopsSetting};

const SIDEBOARD: [&str; 2] = [names::KRENKO_MOB_BOSS, names::TALRAND_SKY_SUMMONER];

const SEARCH: &Scenario = &Scenario::new("Turtles Forever searches a library and a sideboard")
    .hand(P0, &[names::TURTLES_FOREVER])
    .battlefield(P0, &[names::PLAINS; 4])
    .library(
        P0,
        &[
            names::THALIA_GUARDIAN_OF_THRABEN,
            names::RAGAVAN_NIMBLE_PILFERER,
        ],
    )
    .sideboard(P0, &SIDEBOARD)
    .actions(&[
        Player(P0).casts(names::TURTLES_FOREVER),
        Resolve,
        Player(P0).picks_up_to(names::THALIA_GUARDIAN_OF_THRABEN),
        Player(P0).picks(names::RAGAVAN_NIMBLE_PILFERER),
        Player(P0).picks(names::KRENKO_MOB_BOSS),
        Player(P1).picks(names::THALIA_GUARDIAN_OF_THRABEN),
        Player(P1).picks(names::KRENKO_MOB_BOSS),
    ]);

/// The searcher's first pick may be declined, so it is asked with a list of options, and the
/// later picks with a set of objects.
#[test]
fn every_card_offered_from_outside_the_game_is_in_the_choosers_view() {
    let (mut searches, mut choices) = (0, 0);
    vellum_scenario::visit(&CARDS, SEARCH, |t, s, d| {
        let searching = d.prompt.purpose == Purpose::Search;
        if !searching && d.prompt.purpose != Purpose::Choose {
            return;
        }
        let options =
            (0..d.len()).filter_map(
                |i| match d.candidates.option(vellum_engine::Choice::at(i)) {
                    Some(Opt::Object(slot)) => Some(slot),
                    _ => None,
                },
            );
        let offered: Vec<ObjectId> = (d.object_candidates().chain(options))
            .map(ObjectId::of)
            .collect();
        let id = DecisionId {
            session: SessionId(1),
            seq: 1,
        };
        let view = |viewer, moment| {
            let mut scratch = Scratch::new();
            let obs = observe(s, t, &mut scratch, viewer);
            player_view(t, obs, moment, StopsSetting::SMART, &[])
        };
        let chooser = view(d.decider, Moment::Deciding(id, d, None));
        for slot in offered {
            let card = chooser.objects.iter().find(|o| o.slot == slot);
            assert!(
                card.is_some_and(|card| card.name.is_some()),
                "{slot:?} is offered and not shown: {card:?}"
            );
        }
        if searching {
            searches += 1;
            let waiting = Moment::Thinking {
                resolving: None,
                decision: Some(d),
            };
            let opponent = view(Seat::P1, waiting);
            let named = |name: &&str| {
                opponent
                    .objects
                    .iter()
                    .any(|o| o.name.as_deref() == Some(*name))
            };
            assert!(
                !SIDEBOARD.iter().any(named),
                "an opponent sees the sideboard"
            );
        } else {
            choices += 1;
        }
    })
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(searches >= 2, "{searches} picks of the search were asked");
    assert_eq!(choices, 2, "the opponent chooses two cards");
}
