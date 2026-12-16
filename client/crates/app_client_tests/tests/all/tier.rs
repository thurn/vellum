//! The tier a client draws in across its screens. An Apple laptop that chose Enhanced at startup
//! reported Baseline on the coin flip and Enhanced in game, and its clockwork stood still on the
//! main menu: the tier must stay what the host chose on every screen, and the menu's table must
//! carry the ambient clock the clockwork turns by.

use app_client::{Client, Config, Input};
use kit_base::data::effect::Vfx;
use kit_frame::frame::Frame;
use kit_probe::agent::{self, TreeOptions};
use kit_ui::input::{Input as DeviceInput, Insets, Lifecycle, Size, Tier};
use vellum_protocol::AgentView;
use vellum_protocol::testing::{ScriptBuilder, ViewBuilder};

const MS: u64 = 1_000_000;

/// A client on the start screen at 1440 by 900, drawing in `tier`.
fn on_start(tier: Tier) -> Client {
    let mut client = Client::new(crate::test_data::data(), Config::LARGEST);
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 1440.0,
            height: 900.0,
        },
        scale: 1.0,
        safe_area: Insets::default(),
    }));
    client.handle(Input::Device(DeviceInput::Tier(tier)));
    client.handle(Input::Agents(vec![AgentView {
        name: "random".to_owned(),
        title: vellum_messages::Msg::literal("RANDOM"),
        description: vellum_messages::Msg::literal("The random agent"),
    }]));
    client
}

fn tree(client: &mut Client, now: u64) -> String {
    let frame = client.frame(now);
    agent::tree(frame, &TreeOptions::default()).expect("the whole tree needs no locator")
}

/// The ambient clock the frame's table carries, in seconds: the clockwork's angle follows it.
fn ambient_clock(frame: &Frame) -> Option<f32> {
    frame
        .draws
        .iter()
        .find(|draw| draw.is_vfx() && draw.uv[0] == Vfx::Ambient as u16)
        .map(|draw| draw.params[0])
}

#[test]
fn the_tier_stays_enhanced_from_the_menu_into_a_game() {
    let mut client = on_start(Tier::Enhanced);
    assert!(tree(&mut client, 0).contains("region \"start\""));
    assert_eq!(client.tier(), Tier::Enhanced);
    assert_eq!(client.frame(MS).tier, Tier::Enhanced);

    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    client.handle(Input::Update(Box::new(view.update())));
    assert!(!tree(&mut client, 2 * MS).contains("region \"start\""));
    assert_eq!(client.tier(), Tier::Enhanced);
    assert_eq!(client.frame(3 * MS).tier, Tier::Enhanced);
}

/// A focused test rather than a story: the renderer turns the clockwork by the clock the
/// `Vfx::Ambient` record carries, so the gears are not elements the generic checks see, and no
/// generic check asks that something keeps moving. Stories also cannot choose the tier.
#[test]
fn the_menu_table_turns_the_clockwork_in_enhanced() {
    let mut client = on_start(Tier::Enhanced);
    assert!(tree(&mut client, 0).contains("region \"start\""));
    let first = client.frame(100 * MS).clone();
    let later = client.frame(600 * MS).clone();
    assert!(
        later.ambient_motion,
        "the menu's table keeps waking the host"
    );
    let (Some(then), Some(now)) = (ambient_clock(&first), ambient_clock(&later)) else {
        panic!("the menu's table draws no ambient clock");
    };
    assert!(
        now > then,
        "the ambient clock stood at {then} and then {now}"
    );
}

#[test]
fn the_baseline_menu_draws_no_ambient_layer() {
    let mut client = on_start(Tier::Baseline);
    assert!(tree(&mut client, 0).contains("region \"start\""));
    assert!(ambient_clock(client.frame(100 * MS)).is_none());
}

#[test]
fn safe_mode_and_low_memory_still_draw_baseline() {
    let mut client = on_start(Tier::Enhanced);
    client.handle(Input::SafeMode(true));
    assert_eq!(client.tier(), Tier::Baseline);

    let mut client = on_start(Tier::Enhanced);
    client.handle(Input::Device(DeviceInput::Lifecycle(Lifecycle::LowMemory)));
    assert_eq!(client.tier(), Tier::Baseline);
    // The host's choice cannot bring Enhanced back for the rest of the session.
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    assert_eq!(client.tier(), Tier::Baseline);
}
