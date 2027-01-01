//! A player's Attraction deck is drawn from its count alone, and a press on their junkyard opens a
//! browser of its cards.

use crate::common::MS;
use crate::flat_layer::centre;
use crate::touch::{client_in, tap};
use kit_frame::frame::{Frame, Role};
use kit_ui::input::{Insets, Size};
use vellum_protocol::protocol::{AttractionView, Side, ZoneName};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const SIZES: [Size; 3] = [
    Size {
        width: 1600.,
        height: 900.,
    },
    Size {
        width: 390.,
        height: 844.,
    },
    Size {
        width: 844.,
        height: 390.,
    },
];

/// The place of each pile named `name`, with its count.
fn piles(frame: &Frame, name: &str) -> Vec<(usize, u64)> {
    (frame.resolved.iter().enumerate())
        .filter(|(_, e)| e.role == Role::Pile && frame.name(e.name) == name)
        .map(|(index, e)| (index, e.count))
        .collect()
}

fn lists_viewer(frame: &Frame) -> bool {
    (frame.resolved.iter()).any(|e| e.role == Role::Region && frame.name(e.name) == "viewer")
}

/// The opponent's buried card must stay out of the viewer of the player's junkyard, and a press on
/// an Attraction deck, whose cards nobody sees, must open nothing.
#[test]
fn a_junkyard_opens_its_owners_cards_and_an_attraction_deck_opens_nothing() {
    for size in SIZES {
        let mut builder = ViewBuilder::new();
        for (owner, bottom, face) in [
            (Side::YOU, "Pick-a-Beeble", "Information Booth"),
            (Side::OPPONENT, "Kiddie Coaster", "Information Booth"),
        ] {
            for name in [bottom, face] {
                let card = builder.card(ZoneName::Junkyard, owner, name);
                card.attraction = Some(AttractionView {
                    set: "unf".to_owned(),
                    number: String::new(),
                    lights: 0b10_0010,
                });
            }
        }
        builder.script(ScriptBuilder::reset().build());
        let mut update = builder.update();
        for (seat, cards) in update.view.players.seats.iter_mut().zip([9, 12]) {
            seat.attraction_deck = cards;
        }
        let mut client = client_in(update, size, Insets::default());
        let frame = client.frame(16 * MS);
        let decks = piles(frame, "Attraction deck");
        let mut counts: Vec<u64> = decks.iter().map(|(_, count)| *count).collect();
        counts.sort_unstable();
        assert_eq!(counts, [9, 12]);
        let deck = centre(frame, decks[0].0);
        // The player's own junkyard is the lower of the two on the screen.
        let yours = (piles(frame, "Junkyard").iter())
            .map(|(index, _)| centre(frame, *index))
            .max_by(|a, b| a.y.total_cmp(&b.y))
            .expect("the player's junkyard");
        tap(&mut client, 1, deck);
        client.frame(32 * MS);
        assert!(!lists_viewer(client.frame(1032 * MS)));
        tap(&mut client, 2, yours);
        client.frame(1064 * MS);
        let opened = client.frame(2064 * MS);
        assert!(lists_viewer(opened));
        let lists = |name: &str| {
            (opened.resolved.iter()).any(|e| {
                e.role == Role::Region
                    && (opened.name(e.name).split_once(" #")).is_some_and(|(card, _)| card == name)
            })
        };
        assert!(lists("Information Booth") && lists("Pick-a-Beeble"));
        assert!(!lists("Kiddie Coaster"));
    }
}

/// Ante takes the first place past exile, so the Attraction piles must make way for it.
#[test]
fn the_attraction_piles_stand_clear_of_an_ante() {
    let mut builder = ViewBuilder::new();
    builder.card(ZoneName::Exile, Side::YOU, "Swamp");
    builder.card(ZoneName::Ante, Side::YOU, "Island");
    builder.card(ZoneName::Junkyard, Side::YOU, "Information Booth");
    builder.script(ScriptBuilder::reset().build());
    let mut update = builder.update();
    update.view.players.you_mut().attraction_deck = 9;
    let mut client = client_in(update, SIZES[0], Insets::default());
    let frame = client.frame(16 * MS);
    let mut spans: Vec<[f32; 2]> = (frame.resolved.iter())
        .filter(|e| e.role == Role::Pile)
        .map(|e| {
            let across = e.corners.map(|corner| corner.x);
            [
                across.into_iter().fold(f32::INFINITY, f32::min),
                across.into_iter().fold(f32::NEG_INFINITY, f32::max),
            ]
        })
        .collect();
    spans.sort_unstable_by(|a, b| a[0].total_cmp(&b[0]));
    // The deck is its count on the junkyard, not a pile of its own.
    assert_eq!(spans.len(), 3);
    assert!(piles(frame, "Attraction deck").is_empty());
    assert!(
        spans.windows(2).all(|pair| pair[0][1] <= pair[1][0]),
        "{spans:?}"
    );
}
