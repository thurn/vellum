//! A card a player picked face down while a resolution waits, on the phone layout: it stays in
//! its hand fan (at the exact same place as an unpicked card), clear of the rows' bands, and
//! an opponent's hidden pick exposes no `picked` state.

use game_probe::agent::controls::Names;
use game_probe::agent::soft_lock::has_clickable_answer;
use game_table::table::Place;
use game_table::table::labels::PICKED;
use kit_frame::frame::{Role, StateBits};
use kit_probe::agent::checks::{on_screen, reachable};
use vellum_protocol::protocol::{CardType, Side, ZoneName};
use vellum_protocol::testing::ViewBuilder;

use super::table_compact::{
    card_faults, cards_at, centre, compact_bands, compact_sizes, compact_window, frame_in,
};

fn build_view(mark_picks: bool) -> ViewBuilder {
    let mut view = ViewBuilder::new();
    for side in [Side::YOU, Side::OPPONENT] {
        let creature = view.card(ZoneName::Battlefield, side, "Bear");
        creature.types = vec![CardType::Creature];
        let _other = view.card(ZoneName::Hand, side, "Other");
        let pick = view.card(ZoneName::Hand, side, "Pick");
        pick.hidden_pick = mark_picks;
    }
    view
}

#[test]
fn a_picked_card_stays_in_its_hand_clear_of_the_rows() {
    let picked_view = build_view(true);
    let plain_view = build_view(false);
    for (width, height) in compact_sizes() {
        let window = compact_window(width, height);
        let bands = compact_bands(window).expect("a phone window");
        let frame = frame_in(window, &picked_view);
        let plain = frame_in(window, &plain_view);
        for check in [reachable, on_screen] {
            assert_eq!(
                card_faults(&frame, window, check),
                Vec::<String>::new(),
                "{width}x{height}"
            );
        }
        for side in [Side::YOU, Side::OPPONENT] {
            let place = Place::Card {
                zone: ZoneName::Hand,
                side,
                row: None,
            };
            let hand = cards_at(&frame, place);
            let plain_hand = cards_at(&plain, place);
            assert_eq!(hand.len(), 2, "{width}x{height} {side:?}");
            for (with_pick, without_pick) in hand.iter().zip(plain_hand.iter()) {
                assert!(
                    (centre(with_pick) - centre(without_pick)).length() < 0.5,
                    "{width}x{height} {side:?}: hidden pick moved card from {:?} to {:?}",
                    centre(without_pick),
                    centre(with_pick)
                );
                if side == Side::OPPONENT {
                    assert!(
                        !with_pick.state.has(PICKED),
                        "{width}x{height}: opponent hand card must not expose PICKED"
                    );
                }
                let y = centre(with_pick).y;
                let (own_half, rows) = match side {
                    Side::YOU => (y > height / 2.0, [bands.your_creatures, bands.your_back]),
                    Side::OPPONENT => (
                        y < height / 2.0,
                        [bands.opponent_creatures, bands.opponent_back],
                    ),
                    _ => unreachable!("two seats"),
                };
                assert!(own_half, "{width}x{height} {side:?}: the card is at {y}");
                for band in rows {
                    assert!(
                        y < band.top || y > band.bottom(),
                        "{width}x{height} {side:?}: the card at {y} is in the band {band:?}"
                    );
                }
            }
        }
    }
}

/// The phone stacks a player's artifacts, so a choice among those behind the front one is
/// answered by pressing the pile open. The soft-lock detector used to find nothing to press
/// there and told the player that something had gone wrong.
#[test]
fn a_pile_that_hides_the_only_choices_can_be_answered() {
    let mut view = ViewBuilder::new();
    for name in ["Front", "Middle", "Back"] {
        view.card(ZoneName::Battlefield, Side::YOU, name).types = vec![CardType::Artifact];
    }
    for name in ["Plains", "Island", "Swamp", "Mountain"] {
        view.card(ZoneName::Battlefield, Side::YOU, name).types = vec![CardType::Land];
    }
    let names = Names::default();
    // Wider phones have room to lay the three side by side.
    let mut frame = frame_in(compact_window(393.0, 759.0), &view);
    let mut artifacts = Vec::new();
    for at in 0..frame.resolved.len() {
        let name = frame.name(frame.resolved[at].name);
        if frame.resolved[at].role == Role::Card && ["Front", "Middle", "Back"].contains(&name) {
            artifacts.push(at);
        }
        frame.resolved[at].interactive = false;
    }
    let [behind, .., front] = artifacts[..] else {
        panic!("the artifacts are missing");
    };
    frame.resolved[front].interactive = true;
    assert!(!has_clickable_answer(&names, &frame));
    frame.resolved[behind].state.0 |= StateBits::ELIGIBLE;
    assert!(has_clickable_answer(&names, &frame));
    frame.resolved[front].interactive = false;
    assert!(!has_clickable_answer(&names, &frame));
}
