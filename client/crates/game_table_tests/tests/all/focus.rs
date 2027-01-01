//! Which opponent the phone pager shows.

use game_table::table::Focus;
use vellum_messages::Msg;
use vellum_protocol::PlayerView;
use vellum_protocol::prompt::Purpose;
use vellum_protocol::protocol::{
    Candidate, CandidateView, DecisionId, DecisionView, Kind, ObjectId, SessionId, Side, Status,
    ZoneName,
};
use vellum_protocol::testing::{ViewBuilder, object, one_pick, prompt};

/// A three-player view with one permanent of each player, by seat.
fn pod() -> (PlayerView, [ObjectId; 3]) {
    let mut view = ViewBuilder::new().build();
    let third = view.players.seats[1].clone();
    view.players.seats.push(third);
    let slots = [0, 1, 2].map(|seat| {
        let slot = ObjectId(u16::from(seat));
        let side = Side::new(seat);
        view.objects
            .push(object(slot, ZoneName::Battlefield, side, Some("Bear")));
        view.battlefield.push(slot);
        slot
    });
    (view, slots)
}

/// `view` asking the viewer to choose one of the permanents in `among`.
fn choosing(view: &PlayerView, among: &[ObjectId]) -> PlayerView {
    let mut view = view.clone();
    let candidates = among
        .iter()
        .map(|&slot| CandidateView {
            label: Msg::default(),
            option: Candidate::Object { slot },
            payments: Vec::new(),
            blocks: Vec::new(),
            nth: None,
            text: None,
            targets: Vec::new(),
        })
        .collect();
    view.status = Status::Deciding {
        decision: DecisionView {
            id: DecisionId {
                session: SessionId(1),
                seq: 1,
            },
            kind: Kind::ChooseObject,
            candidates,
            resolving: None,
            resolving_above: 0,
            prompt: Box::new(prompt(Purpose::Choose, "", Vec::new(), one_pick())),
            pass_to: None,
            pass_on: None,
            source: None,
            halt: false,
            cancellable: false,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    };
    view
}

#[test]
fn a_choice_among_one_opponents_permanents_shows_that_opponent() {
    let (view, [_, left, right]) = pod();
    let mut focus = Focus::default();
    let asked = choosing(&view, &[right]);
    assert!(focus.follow(Some(&view), &asked));
    assert_eq!(focus.side, Side::new(2));

    // A board the player then looks at by hand stays while the same opponent is chosen from.
    focus.choose(Side::OPPONENT, asked.turn.number);
    assert!(!focus.follow(Some(&asked), &asked));
    assert_eq!(focus.side, Side::OPPONENT);

    // A choice from several players' permanents leaves the focus alone.
    let mut focus = Focus::default();
    assert!(!focus.follow(Some(&view), &choosing(&view, &[left, right])));
    assert_eq!(focus.side, Side::OPPONENT);
}
