//! A craft's choice of materials from the battlefield and the graveyard at once, with a card that
//! is no material on top of the graveyard. The pile is outlined all the same, since a creature
//! card lies under it. A click on it opens the pile viewer, where only that creature card is
//! outlined and a click picks it, and "Done" closes the viewer.
//!
//! The story's generic checks cover the layout of the viewer. This test also reads the click
//! that picking a card there sends, which no frame check can see.

use app_client::command::SessionCommand;
use app_client::driver::Recording;
use app_client::{Client, Config, Input};
use game_probe::story::{Body, Story};
use kit_frame::frame::{Frame, Role, StateBits};
use kit_ui::input::{Input as DeviceInput, Insets, PointerPhase, Tier};
use vellum_protocol::prompt::Click;
use vellum_protocol::script::Subject;

use super::flat_layer::{centre, fill_glyphs, find, pointer};

const TICK: u64 = 8_333_333;
const PILE: &str = "Your graveyard";
/// The card on top of the graveyard, an instant.
const TOP: &str = "Counterspell";
/// The creature card under it.
const MATERIAL: &str = "Grizzly Bears";

struct Craft {
    client: Client,
    now: u64,
}

impl Craft {
    /// The captured pick at rest, with the commands sent while it settled read away.
    fn new() -> Self {
        let story = Story::parse(include_str!(
            "../../../game_table/stories/craft-graveyard-pile-click.story"
        ))
        .expect("the craft capture parses");
        let Body::Capture { capture, .. } = story.body else {
            panic!("the craft story is a capture");
        };
        let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
        client.set_looking(true);
        client.handle(Input::Device(DeviceInput::Surface {
            size: story.header.window,
            scale: capture.scale,
            safe_area: Insets::default(),
        }));
        client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
        for update in Recording(capture.messages).views().unwrap() {
            client.handle(Input::Update(Box::new(update)));
        }
        client.frame(0);
        fill_glyphs(&mut client);
        let mut craft = Self { client, now: 0 };
        craft.settle();
        while craft.client.next_command().is_some() {}
        craft
    }

    fn settle(&mut self) -> &Frame {
        for _ in 0..600 {
            self.now += TICK;
            self.client.frame(self.now);
        }
        self.client.frame(self.now)
    }

    fn press(&mut self, role: Role, name: &str) {
        let frame = self.settle();
        let at = centre(frame, find(frame, role, name));
        self.client.handle(pointer(PointerPhase::Down, at));
        self.client.handle(pointer(PointerPhase::Up, at));
        self.settle();
    }

    /// Whether the graveyard card named `name` is outlined as one to pick.
    fn outlined(&mut self, name: &str) -> bool {
        let frame = self.settle();
        let card = find(frame, Role::Card, name);
        frame.resolved[card].state.has(StateBits::ELIGIBLE)
    }

    fn viewing(&mut self) -> bool {
        let frame = self.settle();
        (frame.resolved.iter()).any(|e| e.role == Role::Region && frame.name(e.name) == "viewer")
    }
}

#[test]
fn a_material_under_the_graveyards_top_card_is_picked_in_the_viewer() {
    let mut craft = Craft::new();
    assert!(craft.outlined(TOP), "the pile is outlined on its top card");
    craft.press(Role::Pile, PILE);
    assert!(craft.viewing(), "a click on the pile opens its viewer");
    assert!(
        !craft.outlined(TOP),
        "no material is outlined in the viewer"
    );
    assert!(craft.outlined(MATERIAL), "the creature card is outlined");
    let frame = craft.settle();
    let slot = frame.resolved[find(frame, Role::Card, MATERIAL)].id.0;
    craft.press(Role::Card, MATERIAL);
    let Some(SessionCommand::Click(request)) = craft.client.next_command() else {
        panic!("a click on the material goes to the prompt");
    };
    let picked = Subject::Object {
        slot: vellum_protocol::protocol::ObjectId(slot.try_into().unwrap()),
    };
    assert_eq!(request.click, Click::On { on: picked });
    craft.press(Role::Button, "Done");
    assert!(!craft.viewing(), "Done closes the viewer");
    assert!(craft.outlined(TOP), "the pile is outlined again");
}
