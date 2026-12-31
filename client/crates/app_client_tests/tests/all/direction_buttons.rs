//! "Choose left or right" in a game of three: each button says which player its direction names,
//! and the focused one highlights that player's orb, or their badge on a phone.

use app_client::{Client, Input};
use kit_base::tokens::color;
use kit_frame::frame::{Draw, Frame, Place, Role};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, Size};
use vellum_messages::Msg;
use vellum_protocol::prompt::{ModeOption, ModeSelection, Purpose, ShapeBody};
use vellum_protocol::protocol::Side;
use vellum_protocol::testing::ViewBuilder;

use super::flat_layer::client;
use super::prompts::{deciding, prompt};

const MS: u64 = 1_000_000;

fn direction(label: &str, index: u16, player: Side) -> ModeOption {
    ModeOption {
        label: Msg::literal(label.to_owned()),
        candidate: Some(index),
        additional_cost: None,
        name: None,
        pawprints: None,
        token_printing: None,
        face_down: false,
        player: Some(player),
        sticker: None,
    }
}

/// A client asked for a direction in a game of three, in a window of `size`.
fn asked(size: (f32, f32)) -> Client {
    let body = ShapeBody::Mode {
        about: Vec::new(),
        piles: Vec::new(),
        selection: Some(ModeSelection {
            remaining: 1,
            repeat: false,
            picked: vec![0, 0],
            options: vec![
                direction("Left", 0, Side::new(1)),
                direction("Right", 1, Side::new(2)),
            ],
            spree: None,
            shared: None,
            range: false,
            optional: false,
            budget: None,
        }),
        displays: Vec::new(),
    };
    let question = prompt(Purpose::OneOf, "Choose left or right.", Vec::new(), body);
    let mut input = deciding(&ViewBuilder::sample(), question, Vec::new());
    let Input::Update(update) = &mut input else {
        unreachable!("deciding is a view update");
    };
    let third = update.view.players.seats[1].clone();
    update.view.players.seats.push(third);
    let mut client = client();
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: size.0,
            height: size.1,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    client.handle(input);
    client
}

/// The frame two seconds after `at`, with the focus on the button named `name`.
fn focused(client: &mut Client, at: u64, name: &str) -> Frame {
    let frame = client.frame(at * MS);
    let button = (frame.resolved.iter())
        .find(|element| element.role == Role::Button && frame.name(element.name) == name)
        .unwrap_or_else(|| panic!("no button {name}"));
    let (id, place) = (button.id, button.place);
    assert_eq!(place, Place::Layer);
    client.set_focus(id, place);
    client.show_focus();
    client.frame((at + 2_000) * MS).clone()
}

#[test]
fn a_focused_direction_highlights_the_orb_it_names() {
    let mut client = asked((1440.0, 900.0));
    let mark = |frame: &Frame| {
        let mark = (frame.resolved.iter())
            .find(|element| element.role == Role::Mark && frame.name(element.name) == "focused")
            .expect("a player is highlighted");
        mark.corners.iter().map(|corner| corner[0]).sum::<f32>()
    };
    let left = mark(&focused(&mut client, 2_000, "Left (Opponent 1)"));
    let right = mark(&focused(&mut client, 6_000, "Right (Opponent 2)"));
    assert!(left < right, "{left} {right}");
}

#[test]
fn a_focused_direction_rings_the_badge_it_names_in_a_narrow_window() {
    let mut client = asked((393.0, 759.0));
    // A panel keeps its border's color where other records keep their part of a texture.
    let borders = |draw: &Draw| draw.uv == color::CYAN.map(u16::from);
    // Where the highlight's color is drawn, across the window.
    let ringed = |frame: &Frame| {
        let across: Vec<f32> = (frame.draws.iter())
            .filter(|draw| borders(draw))
            .map(|draw| draw.model[3])
            .collect();
        assert!(!across.is_empty(), "a badge is ringed");
        across.iter().sum::<f32>() / across.len() as f32
    };
    assert!(
        !client.frame(MS).draws.iter().any(borders),
        "nothing is ringed before a button is focused"
    );
    let left = ringed(&focused(&mut client, 2_000, "Left (Opponent 1)"));
    let right = ringed(&focused(&mut client, 6_000, "Right (Opponent 2)"));
    assert!(left < right, "{left} {right}");
}
