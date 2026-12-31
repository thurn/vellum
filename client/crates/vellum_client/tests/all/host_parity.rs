//! Every app request and host input has a home in the shipped desktop app. Keep these
//! matches exhaustive so a new variant requires a decision about the C interface.

use app_client::Input;
use app_client::command::Request;
use kit_ui::input::{Input as Device, Lifecycle, TextChange, Thermal};

#[derive(Debug, PartialEq, Eq)]
enum HandledBy {
    Interface(&'static str),
    Library(&'static str),
    DeveloperHost(&'static str),
}

use HandledBy::{DeveloperHost, Interface, Library};

fn request(request: &Request) -> HandledBy {
    match request {
        Request::BeginTextEntry { .. } => Interface("VELLUM_REQUEST_BEGIN_TEXT_ENTRY"),
        Request::UpdateTextEntry { .. } => Interface("VELLUM_REQUEST_UPDATE_TEXT_ENTRY"),
        Request::EndTextEntry => Interface("VELLUM_REQUEST_END_TEXT_ENTRY"),
        Request::Copy(_) => Interface("VELLUM_REQUEST_COPY"),
        Request::Paste => Interface("VELLUM_REQUEST_PASTE"),
        Request::Share { .. } => Interface("VELLUM_REQUEST_SHARE"),
        Request::ShareText(_) => Interface("VELLUM_REQUEST_SHARE_TEXT"),
        Request::Haptic(_) => Interface("VELLUM_REQUEST_HAPTIC"),
        Request::OpenUrl(_) => Interface("VELLUM_REQUEST_OPEN_URL"),
        Request::Quit => Interface("VELLUM_REQUEST_QUIT"),
        Request::Uninstall => Interface("VELLUM_REQUEST_UNINSTALL"),
        Request::SwapLibrary(_) => Interface("VELLUM_REQUEST_SWAP"),
        Request::Reload(_) => Interface("VELLUM_REQUEST_RELOAD"),
        Request::SetCursor(_) => Interface("VELLUM_REQUEST_SET_CURSOR"),
        Request::Attention => Interface("VELLUM_REQUEST_ATTENTION"),
        Request::FreezeFrame | Request::SaveBug { .. } => {
            Library("The feed saves reports and the native surface captures frames.")
        }
        Request::SaveSettings(_) => Library(
            "The feed saves settings. The host reads window changes through vellum_client_window_settings and gives the library the actual fullscreen state through vellum_client_frame_window.",
        ),
        Request::Music(_) | Request::Audio { .. } => Library("The feed owns audio."),
        Request::Replay { .. } => DeveloperHost("Switching recordings is a testing screen tool."),
        Request::ConsoleRun(_) | Request::ConsoleSaveHistory(_) => {
            Library("The feed owns the console service thread and history file.")
        }
        Request::UseVersion(_) => Interface("VELLUM_REQUEST_USE_VERSION"),
        Request::UpdateNow => Library("The swap watch in the library queues the swap."),
    }
}

fn input(input: &Input) -> HandledBy {
    match input {
        Input::Device(device) => device_input(device),
        Input::Invite(_) => Interface("vellum_client_invite"),
        Input::UpdateAvailable(_) => Interface("vellum_client_update_available"),
        Input::Data(_) | Input::DataError(_) => {
            DeveloperHost("Hot editing tuning data is a development tool.")
        }
        Input::Recordings(_) => DeveloperHost("The testing screen lists available recordings."),
        Input::Failure(_)
        | Input::Settings(_)
        | Input::Telemetry(_)
        | Input::Stories(_)
        | Input::BugSaved(_)
        | Input::Calibrated { .. }
        | Input::Nudge
        | Input::ConsoleReply(_)
        | Input::ConsoleHistory(_)
        | Input::ConsoleSaves(_)
        | Input::ConsoleSuggestion(_)
        | Input::SafeMode(_)
        | Input::ChooseTableScene(_)
        | Input::ResetSettings
        | Input::UiReset => Library("The library supplies the app's data and services."),
        Input::Update(_)
        | Input::Cards(_)
        | Input::MoreCards(_)
        | Input::Reply(_)
        | Input::Updating(_)
        | Input::UpdateReady(_)
        | Input::Updated(_)
        | Input::Version(_)
        | Input::Agents(_)
        | Input::SavedGame(_)
        | Input::Multiplayer { .. }
        | Input::Lobbies(_)
        | Input::Links(_)
        | Input::GameStopped(_)
        | Input::GameStarted { .. }
        | Input::AiMove { .. }
        | Input::Room(_)
        | Input::Supplements(_)
        | Input::LeaveRecovery
        | Input::Joining(_)
        | Input::ResumeRoom => Library("The session and updater run in the library."),
    }
}

fn device_input(device: &Device) -> HandledBy {
    match device {
        Device::Surface { .. } => Interface("vellum_client_surface_window"),
        Device::Keyboard(_) => Interface("vellum_client_keyboard"),
        Device::Pointer(_) => Interface("vellum_client_pointer and vellum_client_pointer_wheel"),
        Device::Key(_) => Interface("vellum_client_key"),
        Device::FileDropped { .. } => Interface("vellum_client_file_dropped"),
        Device::Pad(_) => Interface("vellum_client_pad"),
        Device::Nav(_) => Library("The library maps keys and controller events to navigation."),
        Device::Text(change) => match change {
            TextChange::Replace(_) => Interface("vellum_client_text"),
            TextChange::Insert(_) => Interface("vellum_client_text_insert"),
            TextChange::Preedit(_) => Interface("vellum_client_text_preedit"),
        },
        Device::Paste(_) => Interface("vellum_client_paste"),
        Device::Lifecycle(lifecycle) => match lifecycle {
            Lifecycle::Suspended => Interface("vellum_client_lifecycle / VELLUM_SUSPENDED"),
            Lifecycle::Resumed => Interface("vellum_client_lifecycle / VELLUM_RESUMED"),
            Lifecycle::LowMemory => Interface("vellum_client_lifecycle / VELLUM_LOW_MEMORY"),
            Lifecycle::Focused(focused) => Interface(if *focused {
                "vellum_client_lifecycle / VELLUM_FOCUSED"
            } else {
                "vellum_client_lifecycle / VELLUM_UNFOCUSED"
            }),
            Lifecycle::Thermal(thermal) => Interface(match thermal {
                Thermal::Nominal => "vellum_client_lifecycle / VELLUM_THERMAL_NOMINAL",
                Thermal::Fair => "vellum_client_lifecycle / VELLUM_THERMAL_FAIR",
                Thermal::Serious => "vellum_client_lifecycle / VELLUM_THERMAL_SERIOUS",
                Thermal::Critical => "vellum_client_lifecycle / VELLUM_THERMAL_CRITICAL",
            }),
        },
        Device::Fullscreen(_) => Interface("vellum_client_fullscreen"),
        Device::WindowSize { .. } => Interface("vellum_client_window_size"),
        Device::ReduceMotion(_) => Interface("vellum_client_reduce_motion"),
        Device::Language(_) => {
            Interface("vellum_client_new_with_language and vellum_client_language")
        }
        Device::PlayerName(_) => Interface("vellum_client_player_name"),
        Device::OpenConsole => Interface("vellum_client_open_console"),
        Device::Assets(_) => Library("The native surface owns the renderer and asset workers."),
        Device::Platform { .. } => Library("The library knows the operating system it runs on."),
        Device::Tier(_) => Library("The library chooses the tier from settings and its GPU probe."),
    }
}

#[test]
fn requests_and_inputs_have_a_host_route() {
    let header = include_str!("../../include/vellum_client.h");
    assert_eq!(
        request(&Request::Reload(None)),
        Interface("VELLUM_REQUEST_RELOAD")
    );
    assert_eq!(
        input(&Input::Invite("vellum://j/abc".into())),
        Interface("vellum_client_invite")
    );
    assert!(header.contains("vellum_client_invite"));
    assert_eq!(
        input(&Input::UpdateAvailable(Some(
            "altstore-classic://install?url=https://releases.playvellum.com/Vellum.ipa".into()
        ))),
        Interface("vellum_client_update_available")
    );
    assert!(header.contains("vellum_client_update_available"));
    for device in [
        Device::Lifecycle(Lifecycle::Focused(false)),
        Device::Lifecycle(Lifecycle::Thermal(Thermal::Nominal)),
        Device::Lifecycle(Lifecycle::Thermal(Thermal::Fair)),
        Device::Lifecycle(Lifecycle::Thermal(Thermal::Serious)),
        Device::Lifecycle(Lifecycle::Thermal(Thermal::Critical)),
        Device::Fullscreen(true),
        Device::Keyboard(0.0),
        Device::ReduceMotion(true),
        Device::OpenConsole,
    ] {
        let Interface(route) = input(&Input::Device(device)) else {
            panic!("this input comes from the host");
        };
        assert!(
            route.split(" / ").all(|name| header.contains(name)),
            "{route}"
        );
    }
}
