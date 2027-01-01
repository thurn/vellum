//! Choosing a target among the abilities on the stack. The session sends such a choice with no
//! prompt state (`ShapeBody::Candidates`), so the client marks the abilities and answers with the
//! one that is pressed.

use app_client::Client;
use app_client::Input;
use app_client::command::SessionCommand;
use game_table::table::labels::ABILITY_ROLE;
use kit_frame::frame::{Frame, Role, StateBits};
use kit_ui::input::Input as DeviceInput;
use kit_ui::input::{Insets, Nav, NavEvent, NavPhase, PointerPhase, Size};
use vellum_messages::Msg;
use vellum_protocol::ipc::ChooseRequest;
use vellum_protocol::prompt::{Purpose, ShapeBody};
use vellum_protocol::protocol::{
    Candidate, CandidateIndex, CandidateView, DecisionView, Kind, SessionId, Side, StackItem,
    Status, ZoneName,
};
use vellum_protocol::testing::ViewBuilder;
use vellum_protocol::{GameUpdate, PlayerView};

use super::flat_layer::{self, client, decision, pointer};
use super::prompts::prompt;

const MS: u64 = 1_000_000;

fn trigger(name: &str) -> StackItem {
    StackItem::Ability {
        door: None,
        source: None,
        ability: 0,
        granted: false,
        name: name.to_owned(),
        triggered: true,
        taps_to_pay: None,
        chapter: None,
        chapters: None,
        crew: None,
        station: false,
        speed: None,
        party: None,
        related_object: None,
        cycling: false,
        firebending: false,
        nth: 0,
        text: None,
        title: None,
        controller: Side::OPPONENT,
        targets: Vec::new(),
        x: Some(0),
        count: 1,
    }
}

pub(super) fn target(label: &str, option: Candidate) -> CandidateView {
    CandidateView {
        label: Msg::literal(label),
        option,
        payments: Vec::new(),
        blocks: Vec::new(),
        nth: None,
        text: None,
        targets: Vec::new(),
    }
}

/// A client asked to choose between two abilities on the stack, which has a spell between them.
fn asked() -> Client {
    let mut client = client();
    let mut view = ViewBuilder::new();
    let spell = view.card(ZoneName::Stack, Side::OPPONENT, "Thought-Knot Seer");
    let spell = StackItem::Spell {
        slot: spell.slot,
        targets: Vec::new(),
        x: Some(0),
        paid: Vec::new(),
        count: 1,
        taps_to_pay: None,
    };
    let mut view = view.build();
    view.stack = vec![trigger("Mountain"), spell, trigger("Swamp")];
    view.status = choosing(vec![
        target("Mountain's ability", Candidate::Ability { place: 0 }),
        target("Swamp's ability", Candidate::Ability { place: 2 }),
    ]);
    show(&mut client, view, 0);
    client
}

/// Hands `client` the game as `view` has it and draws it until it rests, from `at` on.
fn show(client: &mut Client, view: PlayerView, at: u64) {
    client.handle(Input::Update(Box::new(GameUpdate {
        session: SessionId(1),
        view,
    })));
    client.frame(at);
    client.frame(at + 5_000 * MS);
}

/// A decision to target one of `candidates`, which the session holds no prompt state for.
fn choosing(candidates: Vec<CandidateView>) -> Status {
    let mut unheld = prompt(
        Purpose::Target,
        "Choose a target.",
        Vec::new(),
        ShapeBody::Candidates,
    );
    unheld.words.cancel = Msg::literal("Cancel");
    Status::Deciding {
        decision: DecisionView {
            id: decision(),
            kind: Kind::Target,
            candidates,
            resolving: None,
            resolving_above: 0,
            prompt: Box::new(unheld),
            pass_to: None,
            pass_on: None,
            source: None,
            halt: false,
            cancellable: true,
            undo: 0,
            undo_depth: 0,
            refused: Vec::new(),
            acting_for: None,
            shortcuts: Vec::new(),
        },
    }
}

fn ability(frame: &Frame, name: &str) -> usize {
    (frame.resolved.iter())
        .position(|element| element.role == ABILITY_ROLE && frame.name(element.name) == name)
        .expect("the ability is on the stack")
}

/// The dock had a button for each ability, tall enough to cover the abilities themselves.
#[test]
fn an_ability_on_the_stack_is_marked_and_has_no_button() {
    let mut client = asked();
    let frame = client.frame(8_000 * MS);
    for name in ["Mountain", "Swamp"] {
        let element = &frame.resolved[ability(frame, name)];
        assert!(element.interactive && element.state.has(StateBits::ELIGIBLE));
    }
    assert!(!frame.resolved.iter().any(|element| {
        element.role == Role::Button && frame.name(element.name).ends_with("ability")
    }));
    let faults = game_probe::agent::stack_covered(frame, &flat_layer::context());
    assert!(faults.is_empty(), "{:?}", faults[0].message);
}

#[test]
fn pressing_an_ability_on_the_stack_chooses_it() {
    let mut client = asked();
    let frame = client.frame(8_000 * MS);
    let index = ability(frame, "Swamp");
    let at = kit_probe::agent::press_point(frame, index as u32).expect("a press reaches it");
    client.handle(pointer(PointerPhase::Down, at));
    client.handle(pointer(PointerPhase::Up, at));
    assert_eq!(
        client.next_command(),
        Some(SessionCommand::Choose(ChooseRequest {
            decision: decision(),
            index: CandidateIndex(1),
            continuation: None,
        }))
    );
}

/// The main action key chooses the first candidate of a payment, which has a button. It must not
/// choose a target for the player.
#[test]
fn the_main_action_key_chooses_no_target() {
    let mut client = asked();
    client.handle(Input::Device(DeviceInput::Nav(NavEvent {
        action: Nav::Primary,
        phase: NavPhase::Down,
    })));
    assert_eq!(client.next_command(), None);
}

/// A phone's stack shows only some of a long stack. With the abilities to choose between beneath
/// the ones in view, none could be seen or pressed, and the client reported itself stuck.
#[test]
fn a_narrow_window_scrolls_the_stack_to_the_targets_and_back() {
    let mut client = client();
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 375.0,
            height: 647.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    let mut view = ViewBuilder::new().build();
    view.stack = ["Mountain", "Swamp", "Island", "Forest"]
        .map(trigger)
        .to_vec();
    let resting = view.status.clone();
    view.status = choosing(vec![
        target("Mountain's ability", Candidate::Ability { place: 0 }),
        target("Swamp's ability", Candidate::Ability { place: 1 }),
    ]);
    show(&mut client, view.clone(), 0);
    let frame = client.frame(8_000 * MS);
    let element = &frame.resolved[ability(frame, "Swamp")];
    assert!(element.interactive && element.state.has(StateBits::ELIGIBLE));

    view.status = resting;
    show(&mut client, view, 10_000 * MS);
    let frame = client.frame(18_000 * MS);
    ability(frame, "Forest");
}

/// Two abilities of one source looked alike to a question about paying for one of them, which
/// named only their source.
#[test]
fn a_question_about_an_ability_marks_that_ability_alone() {
    let mut client = client();
    let mut view = ViewBuilder::new().build();
    view.stack = vec![trigger("Mountain"), trigger("Swamp")];
    view.status = choosing(Vec::new());
    let Status::Deciding { decision } = &mut view.status else {
        unreachable!("the view has a decision");
    };
    let mut asked = prompt(
        Purpose::UnlessPays,
        "Pay {4}?",
        Vec::new(),
        ShapeBody::YesNo {
            about: Vec::new(),
            places: None,
        },
    );
    asked.about_ability = Some(0);
    *decision.prompt = asked;
    show(&mut client, view, 0);
    let frame = client.frame(8_000 * MS);
    let selected = |name| {
        let element = &frame.resolved[ability(frame, name)];
        element.state.has(StateBits::SELECTED)
    };
    assert!(selected("Mountain") && !selected("Swamp"));
}
