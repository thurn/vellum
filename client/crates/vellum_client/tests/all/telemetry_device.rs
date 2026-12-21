//! A phone's device in analytics: the model and memory its host passed at start, and the thermal
//! state it reports, which `game_finished` reads as the hottest state of the game.

use app_client::Input;
use kit_ui::input::{Input as DeviceInput, Lifecycle, Thermal};
use vellum_client::app::telemetry::Hooks;
use vellum_client::app::telemetry::host::set_device;
use vellum_session::SessionId;
use vellum_session::protocol::OutcomeView;

use super::telemetry::{data_dir, events_named, logs_on, unreachable};

fn thermal(state: Thermal) -> Input {
    Input::Device(DeviceInput::Lifecycle(Lifecycle::Thermal(state)))
}

#[test]
fn mobile_tier_events_include_probe_times_and_a_thermal_drop_before_the_first_frame() {
    use vellum_client::tier::Tiered;
    use vellum_host::Opened;

    let data = data_dir("device-tier");
    let mut hooks = Hooks::start(data.0.clone(), Some(&logs_on()), unreachable());
    let opened = Opened {
        display_hz: 60.0,
        adapter: "mobile".to_owned(),
    };
    let tier = Tiered {
        setting: "automatic".to_owned(),
        median_ms: Some(4.0),
        slowest_ms: Some(9.0),
        took_ms: 31.0,
        probe_frames: Some(5),
        interval_ms: 1000.0 / 60.0,
        tier: "enhanced".to_owned(),
    };
    hooks.opened(&opened, Some(&tier), None);
    hooks.input(&thermal(Thermal::Serious));
    hooks.thermal_drop();
    let chosen = events_named(&hooks, "tier_chosen");
    assert_eq!(chosen.len(), 1);
    assert_eq!(chosen[0]["median_ms"], 4.0);
    assert_eq!(chosen[0]["slowest_ms"], 9.0);
    let changes = events_named(&hooks, "tier_changed");
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0]["from"], "enhanced");
    assert_eq!(changes[0]["to"], "baseline");
    assert_eq!(changes[0]["reason"], "thermal");
}

fn game(hooks: &mut Hooks, session: u32, heat: &[Thermal]) {
    hooks.input(&Input::GameStarted {
        session: SessionId(session),
        game: None,
        resumed: false,
    });
    for state in heat {
        hooks.input(&thermal(*state));
    }
    hooks.game_over(SessionId(session), &OutcomeView::Draw, 3, None, 0);
}

#[test]
fn a_phones_model_memory_and_heat_reach_its_events_and_each_game_reports_its_hottest_state() {
    // The C header test passes the same device through `VellumConfig`, in the same process.
    set_device(Some("iPhone15,2".to_owned()), 6 << 30);
    let data = data_dir("device-heat");
    let settings = logs_on();
    let mut hooks = Hooks::start(data.0.clone(), Some(&settings), unreachable());
    hooks.input(&thermal(Thermal::Fair));
    game(&mut hooks, 1, &[Thermal::Serious, Thermal::Fair]);
    game(&mut hooks, 2, &[]);

    let finished = events_named(&hooks, "game_finished");
    assert_eq!(finished.len(), 2);
    for event in &finished {
        assert_eq!(event["device_model"], "iPhone15,2");
        assert_eq!(event["memory_gb"], 6);
        assert_eq!(event["thermal_state"], "fair");
    }
    assert_eq!(finished[0]["max_thermal_state"], "serious");
    assert_eq!(
        finished[1]["max_thermal_state"], "fair",
        "a game starts as hot as the phone is"
    );
}
