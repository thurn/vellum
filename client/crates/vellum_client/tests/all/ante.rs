//! A game started for ante, through the app's session host.

use std::sync::mpsc::channel;

use vellum_protocol::protocol::{Side, Status, ZoneName};
use vellum_protocol::{CandidateIndex, StartRequest};

/// Each player has a card in their ante pile, face up, at the first view that shows the
/// opening hands, which is the one that asks whether to keep them.
#[test]
fn a_game_started_for_ante_has_a_card_in_each_ante_pile_before_the_hands_are_kept() {
    let dir = tempfile::tempdir().expect("a folder");
    let data = dir.path();
    let dirs = vellum_shell::Dirs {
        data: data.to_owned(),
        logs: data.join("logs"),
        bugs: data.join("bugs"),
    };
    let (sent, views) = channel();
    let sessions = vellum_shell::sessions(&vellum_cards::CARDS, &dirs, move |view| {
        sent.send(view).unwrap();
    });
    sessions
        .start(&StartRequest {
            mode: None,
            match_length: vellum_protocol::MatchLength::One,
            format: None,
            opponents: None,
            agent: "random".to_owned(),
            seed: Some(42),
            fair: false,
            deck: vellum_protocol::RANDOM_DECK.to_owned(),
            opponent_deck: None,
            work: None,
            ante: true,
            supplements: Vec::new(),
        })
        .unwrap();
    let view = loop {
        let update = views.recv().expect("the game sends a view");
        let Status::Deciding { decision } = &update.view.status else {
            continue;
        };
        let dealt = (update.view.objects.iter()).any(|o| o.zone == ZoneName::Hand);
        if dealt {
            break update.view;
        }
        // Winning the coin flip asks first whether to play or draw, with no hand yet.
        sessions.choose(decision.id, CandidateIndex(0)).unwrap();
    };
    assert_eq!(view.turn.number, 0, "a turn has begun: {:?}", view.turn);
    for side in [Side::YOU, Side::OPPONENT] {
        let ante: Vec<_> = (view.objects.iter())
            .filter(|o| o.zone == ZoneName::Ante && o.owner == side)
            .collect();
        assert_eq!(ante.len(), 1, "{side:?}: {ante:?}");
        assert!(ante[0].name.is_some(), "{side:?}: the card is face down");
    }
}
