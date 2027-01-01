//! Both seats follow a spell with rebound into exile and back onto the stack.

use crate::common::views;
use vellum_cards::names::{ARTFUL_MANEUVER, GRIZZLY_BEARS, ISLAND, PLAINS};
use vellum_engine::TurnStep;
use vellum_protocol::protocol::{StackItem, ZoneName};
use vellum_protocol::script::Act;
use vellum_scenario::prelude::{DecisionKind, ME, P0, P1, Resolve, Scenario, advance_to};

#[test]
fn both_players_see_the_rebounding_card_fly_to_exile_and_back() {
    const BOARD: Scenario = Scenario::new("Rebound")
        .at(1, P0, TurnStep::End)
        .hand(P0, &[ARTFUL_MANEUVER])
        .battlefield(P0, &[PLAINS, PLAINS, GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.casts(ARTFUL_MANEUVER),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, ARTFUL_MANEUVER),
            Resolve,
        ]);
    let frames = views(&BOARD, |_, _, _| {});
    for seat in [0, 1] {
        let flights: Vec<_> = frames
            .iter()
            .filter_map(|frame| frame[seat].script.as_ref())
            .flat_map(|script| script.beats.iter().flatten())
            .filter_map(|step| match &step.act {
                Act::Fly { from, object, .. }
                    if object.name.as_deref() == Some(ARTFUL_MANEUVER) =>
                {
                    Some((*from, object.zone))
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            flights,
            [
                (ZoneName::Hand, ZoneName::Stack),
                (ZoneName::Stack, ZoneName::Exile),
                (ZoneName::Exile, ZoneName::Stack),
            ]
        );
    }
}

#[test]
fn cancelling_the_new_target_restores_the_private_offer() {
    use crate::play::Play;
    use vellum_engine::card::Purpose;
    use vellum_protocol::protocol::{Candidate, Side};
    use vellum_session::Status;

    const BOARD: Scenario = Scenario::new("Cancel rebound")
        .at(2, P1, TurnStep::End)
        .hand(P0, &[ARTFUL_MANEUVER])
        .battlefield(P0, &[PLAINS, PLAINS, GRIZZLY_BEARS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .library(P0, &[ISLAND; 6])
        .library(P1, &[ISLAND; 6]);
    let mut play = Play::scenario(&BOARD);
    let bears = play.named(GRIZZLY_BEARS, ZoneName::Battlefield, Side::YOU)[0];
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    play.choose(|c| *c == Candidate::Object { slot: bears });
    while !play.decision().prompt.is(Purpose::CastOffer) {
        play.choose(|c| *c == Candidate::Pass);
    }
    assert!(!matches!(
        play.game.opponent_view().status,
        Status::Deciding { .. }
    ));
    let offer = play.prompt();
    let log = play.game.replay().log.len();
    play.choose(|c| matches!(c, Candidate::Cast { .. }));
    assert!(play.decision().prompt.is(Purpose::Target));
    assert!(play.decision().cancellable);
    // CR 608.2g: the spell cast as the rebound ability resolves is on top of it, for the
    // seat asked and the seat watching alike.
    let stacked: Vec<_> = play.view.stack_with_resolving().collect();
    assert!(
        matches!(
            stacked[..],
            [StackItem::Ability { .. }, StackItem::Spell { .. }]
        ),
        "{stacked:?}"
    );
    let watched = play.game.opponent_view().stack;
    assert!(
        matches!(
            watched[..],
            [StackItem::Ability { .. }, StackItem::Spell { .. }]
        ),
        "{watched:?}"
    );
    play.view = play.game.cancel().unwrap();
    assert_eq!(play.game.replay().log.len(), log);
    assert_eq!(play.prompt(), offer);
    play.choose(|c| *c == Candidate::Pass);
    assert_eq!(
        play.named(ARTFUL_MANEUVER, ZoneName::Exile, Side::YOU)
            .len(),
        1
    );
}
