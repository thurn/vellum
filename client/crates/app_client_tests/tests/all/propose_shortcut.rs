//! The "Shortcut" button at a priority (`DecisionView::shortcuts`) and the Propose Shortcut modal
//! it opens: "Propose" sends the selected offer with its picks, count and opponent, and
//! "Cancel" returns to the priority with nothing sent.

use app_client::Client;
use app_client::command::SessionCommand;
use kit_frame::frame::{Frame, Role};
use kit_ui::input::PointerPhase;
use vellum_protocol::ipc::ProposeRequest;
use vellum_protocol::multiplayer::{SeatPlayer, SeatView};
use vellum_protocol::prompt::{ButtonId, Purpose};
use vellum_protocol::protocol::{
    AlternativeView, Kind, OptionView, ShortcutOffer, ShortcutRun, Status,
};
use vellum_protocol::testing;

use super::flat_layer::{centre, client, deciding, decision, find, pointer, prompt_button};

/// A millisecond, in the nanoseconds `Client::frame` takes.
const MS: u64 = 1_000_000;

fn alternative(label: &str, works: bool) -> AlternativeView {
    AlternativeView {
        label: label.to_owned(),
        works,
    }
}

fn agent() -> SeatView {
    SeatView {
        player: SeatPlayer::Agent,
        deck: None,
        ready: true,
        connected: true,
    }
}

/// A client at a priority that offers three shortcuts: one that wins, one that runs a number of
/// times and asks which creature to copy, and one that picks one of two opponents.
fn offering() -> Client {
    let prompt = testing::prompt(
        Purpose::Priority,
        "",
        vec![prompt_button(ButtonId::Decline, "Pass", true)],
        testing::one_pick(),
    );
    let mut input = deciding(prompt);
    let app_client::Input::Update(update) = &mut input else {
        unreachable!("deciding is a view update");
    };
    let Status::Deciding { decision } = &mut update.view.status else {
        unreachable!("the view has a decision");
    };
    decision.kind = Kind::Priority;
    decision.cancellable = false;
    let offer = |offer, card: &str, outcome| ShortcutOffer {
        offer,
        card: card.to_owned(),
        summary: String::new(),
        outcome,
        options: Vec::new(),
        opponents: Vec::new(),
    };
    decision.shortcuts = vec![
        offer(4, "Exquisite Blood", ShortcutRun::Win),
        ShortcutOffer {
            options: vec![OptionView {
                label: "Copy".to_owned(),
                alternatives: vec![
                    alternative("Pestermite", true),
                    alternative("Zealous Conscripts", false),
                    alternative("Deceiver Exarch", true),
                ],
            }],
            ..offer(
                5,
                "Kiki-Jiki, Mirror Breaker",
                ShortcutRun::Times {
                    default: 1000,
                    max: 1_000_000,
                },
            )
        },
        ShortcutOffer {
            opponents: vec![agent(), agent()],
            ..offer(6, "Heliod, Sun-Crowned", ShortcutRun::Win)
        },
    ];
    let mut client = client();
    client.handle(input);
    client
}

/// The index of the element of `role` named `name` in `frame`, if it shows one.
fn shown(frame: &Frame, role: Role, name: &str) -> bool {
    (frame.resolved.iter()).any(|element| element.role == role && frame.name(element.name) == name)
}

/// Presses the element of `role` named `name` in a settled frame drawn `at` milliseconds in.
fn press_as(client: &mut Client, at: u64, role: Role, name: &str) {
    let frame = client.frame(at * MS);
    let point = centre(frame, find(frame, role, name));
    client.handle(pointer(PointerPhase::Down, point));
    client.handle(pointer(PointerPhase::Up, point));
}

/// Presses the button named `name` in a settled frame drawn `at` milliseconds in.
fn press(client: &mut Client, at: u64, name: &str) {
    press_as(client, at, Role::Button, name);
}

/// A client with the modal open, two seconds in.
fn opened() -> Client {
    let mut client = offering();
    press(&mut client, 2_000, "Shortcut");
    assert_eq!(client.next_command(), None, "the modal is the client's own");
    client
}

#[test]
fn the_bar_shows_one_shortcut_button_for_every_offer() {
    let mut client = offering();
    let frame = client.frame(2_000 * MS);
    let buttons = (frame.resolved.iter())
        .filter(|element| element.role == Role::Button && frame.name(element.name) == "Shortcut")
        .count();
    assert_eq!(buttons, 1);
    assert!(!shown(frame, Role::Button, "Propose"), "the modal waits");
}

#[test]
fn propose_sends_the_first_offer_as_it_opened() {
    let mut client = opened();
    press(&mut client, 4_000, "Propose");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::Shortcut(ProposeRequest {
            decision: decision(),
            offer: 4,
            count: 0,
            picks: Vec::new(),
            opponent: None,
        }))
    );
    let frame = client.frame(6_000 * MS);
    assert!(!shown(frame, Role::Button, "Propose"), "the modal closed");
}

#[test]
fn propose_sends_the_picked_alternative_and_the_stepped_count() {
    let mut client = opened();
    press_as(
        &mut client,
        4_000,
        Role::MenuItem,
        "Kiki-Jiki, Mirror Breaker",
    );
    // An alternative that doesn't work can't be picked.
    press_as(&mut client, 6_000, Role::MenuItem, "Zealous Conscripts");
    press_as(&mut client, 8_000, Role::MenuItem, "Deceiver Exarch");
    press(&mut client, 10_000, "More");
    press(&mut client, 12_000, "+5");
    assert_eq!(client.next_command(), None, "the modal is the client's own");
    press(&mut client, 14_000, "Propose");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::Shortcut(ProposeRequest {
            decision: decision(),
            offer: 5,
            count: 1006,
            picks: vec![2],
            opponent: None,
        }))
    );
}

#[test]
fn propose_sends_the_chosen_opponent() {
    let mut client = opened();
    press_as(&mut client, 4_000, Role::MenuItem, "Heliod, Sun-Crowned");
    press(&mut client, 6_000, "Opponent");
    press_as(&mut client, 8_000, Role::MenuItem, "Opponent 2");
    press(&mut client, 10_000, "Propose");
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::Shortcut(ProposeRequest {
            decision: decision(),
            offer: 6,
            count: 0,
            picks: Vec::new(),
            opponent: Some(1),
        }))
    );
}

#[test]
fn cancel_returns_to_the_priority_with_nothing_sent() {
    let mut client = opened();
    press_as(
        &mut client,
        4_000,
        Role::MenuItem,
        "Kiki-Jiki, Mirror Breaker",
    );
    press(&mut client, 6_000, "Cancel");
    assert_eq!(
        client.next_command(),
        None,
        "the session never saw the modal"
    );
    let frame = client.frame(8_000 * MS);
    assert!(!shown(frame, Role::Button, "Propose"), "the modal closed");
    assert!(shown(frame, Role::Button, "Pass"), "the priority is back");
    // The modal opens again as new, with the first offer selected.
    press(&mut client, 10_000, "Shortcut");
    press(&mut client, 12_000, "Propose");
    assert!(matches!(
        client.next_command(),
        Some(SessionCommand::Shortcut(ProposeRequest { offer: 4, .. }))
    ));
}
