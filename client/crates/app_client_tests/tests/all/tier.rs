//! The tier a client draws in across its screens. An Apple laptop that chose Enhanced at startup
//! reported Baseline on the coin flip and Enhanced in game, and its clockwork stood still on the
//! main menu: the tier must stay what the host chose on every screen, and the menu's table must
//! carry the ambient clock the clockwork turns by. The gameplay background a game draws stays
//! the same through tier changes too.

use app_client::{Client, Config, Input};
use kit_base::data::effect::Vfx;
use kit_base::table_scene::TableScene;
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

const FIRST: TableScene = TableScene::new("first test scene");
const SECOND: TableScene = TableScene::new("second test scene");
/// Two backgrounds the renderer lacks, so that the draw has a choice to make.
const TWO: &[TableScene] = &[FIRST, SECOND];

/// The name of a game, in the form of a replay's file stem, for which the draw picks `scene`.
fn game_drawing(scene: TableScene) -> String {
    (0..1_000)
        .map(|n| format!("1765000000.{n:09}-7"))
        .find(|game| TableScene::draw(TWO, Some(game)) == scene)
        .expect("some name draws each scene")
}

fn start(client: &mut Client, game: &str, resumed: bool) {
    client.handle(Input::GameStarted {
        session: vellum_protocol::SessionId(1),
        game: Some(game.to_owned()),
        resumed,
    });
}

/// A game draws its background when it starts, and resuming it, a board arriving, a tier change
/// and a resize keep it. Only a new game draws again.
#[test]
fn a_game_keeps_the_background_it_drew_until_the_next_game() {
    let mut client = on_start(Tier::Baseline).with_table_scenes(TWO);
    assert_eq!(
        client.frame(0).table_scene,
        FIRST,
        "no game draws the first"
    );

    let second = game_drawing(SECOND);
    start(&mut client, &second, false);
    assert_eq!(client.frame(MS).table_scene, SECOND);
    let mut view = ViewBuilder::sample();
    view.script(ScriptBuilder::reset().build());
    client.handle(Input::Update(Box::new(view.update())));
    client.handle(Input::Device(DeviceInput::Tier(Tier::Enhanced)));
    client.handle(Input::Device(DeviceInput::Surface {
        size: Size {
            width: 900.0,
            height: 1440.0,
        },
        scale: 2.0,
        safe_area: Insets::default(),
    }));
    for now in 2..6 {
        assert_eq!(client.frame(now * MS).table_scene, SECOND);
    }
    start(&mut client, &second, true);
    assert_eq!(
        client.frame(7 * MS).table_scene,
        SECOND,
        "a resume keeps it"
    );

    start(&mut client, &game_drawing(FIRST), false);
    assert_eq!(
        client.frame(8 * MS).table_scene,
        FIRST,
        "a new game draws again"
    );
}

/// The console's `background <name>` shows a background for the rest of the session, an unknown
/// one changes nothing, and `background auto` shows the drawn one again without drawing anew.
#[test]
fn the_console_choice_overrides_the_draw_until_auto() {
    let mut client = on_start(Tier::Enhanced).with_table_scenes(TWO);
    start(&mut client, &game_drawing(SECOND), false);
    client.handle(Input::ChooseTableScene(Some(FIRST)));
    assert_eq!(client.frame(MS).table_scene, FIRST);
    assert_eq!(client.drawn_table_scene(), SECOND);

    client.handle(Input::ChooseTableScene(Some(TableScene::new("unknown"))));
    assert_eq!(client.frame(2 * MS).table_scene, FIRST);
    client.handle(Input::Device(DeviceInput::Tier(Tier::Baseline)));
    assert_eq!(client.frame(3 * MS).table_scene, FIRST);
    start(&mut client, &game_drawing(SECOND), false);
    assert_eq!(
        client.frame(4 * MS).table_scene,
        FIRST,
        "the choice lasts the session"
    );

    client.handle(Input::ChooseTableScene(None));
    assert_eq!(client.frame(5 * MS).table_scene, SECOND);
}
