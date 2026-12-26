//! A press on an ante pile opens a browser of that player's anted cards.

use crate::common::MS;
use crate::flat_layer::centre;
use crate::touch::{client_in, tap};
use kit_frame::frame::{Frame, Role, StateBits};
use kit_ui::input::{Insets, Size};
use vellum_protocol::protocol::{Side, ZoneName};
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

/// A buried card only appears when its owner's pile is pressed. The other owner's
/// buried card and the cards in exile must stay out of that viewer.
#[test]
fn pressing_either_ante_opens_only_its_owners_cards() {
    for size in [
        Size {
            width: 1600.,
            height: 900.,
        },
        Size {
            width: 390.,
            height: 844.,
        },
    ] {
        for (top, buried, other) in [
            ("Island", "Plains", "Mountain"),
            ("Forest", "Mountain", "Plains"),
        ] {
            let mut builder = ViewBuilder::new();
            for (owner, bottom, face) in [
                (Side::YOU, "Plains", "Island"),
                (Side::OPPONENT, "Mountain", "Forest"),
            ] {
                for _ in 0..12 {
                    builder.card(ZoneName::Exile, owner, "Swamp");
                }
                for name in [bottom, "Wastes", face] {
                    builder.card(ZoneName::Ante, owner, name);
                }
            }
            builder.script(ScriptBuilder::reset().build());
            let mut client = client_in(builder.update(), size, Insets::default());
            let frame = client.frame(16 * MS);
            let visible = |frame: &Frame, name: &str| {
                frame.resolved.iter().any(|e| {
                    e.role == Role::Card
                        && frame.name(e.name) == name
                        && !e.state.has(StateBits::FACE_DOWN)
                })
            };
            assert!(visible(frame, top));
            assert!(!visible(frame, buried));
            let face = frame
                .resolved
                .iter()
                .find(|e| e.role == Role::Card && frame.name(e.name) == top)
                .unwrap();
            let pile = frame
                .resolved
                .iter()
                .position(|e| e.role == Role::Pile && e.place == face.place)
                .expect("the ante pile over this card");
            let point = centre(frame, pile);
            tap(&mut client, 1, point);
            client.frame(32 * MS);
            let opened = client.frame(1032 * MS);
            assert!(
                opened
                    .resolved
                    .iter()
                    .any(|e| e.role == Role::Region && opened.name(e.name) == "viewer")
            );
            let lists = |name: &str| {
                opened.resolved.iter().any(|e| {
                    e.role == Role::Region
                        && opened
                            .name(e.name)
                            .split_once(" #")
                            .is_some_and(|(card, _)| card == name)
                })
            };
            assert!(lists(top) && lists(buried) && lists("Wastes"));
            assert!(!lists(other) && !lists("Swamp"));
        }
    }
}
