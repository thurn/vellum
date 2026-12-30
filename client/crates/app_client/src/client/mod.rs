//! The client core's two entry points, `Client::handle` and `Client::frame` (docs/vellum-3d.md,
//! "The frame"). Neither entry point reads a clock, starts a thread, takes a lock or touches a
//! file, so the same calls give the same frames. The queues a host drains after each frame, and
//! the other accessors a host reads, are in `host.rs`.

mod bug;
mod bug_hint;
pub use bug_hint::{BUG_HINT_IDLE_NS, BUG_HINT_NAME, BUG_HINT_SHOW_NS};
mod carry;
mod console;
mod data;
mod editing;
mod effort;
mod event;
mod explain;
pub(super) mod faceless;
mod failure;
pub(crate) use crate::command::{Reply, Request, SessionCommand};
pub use event::{Input, JoinFailure, JoinState};
pub use failure::{Failure, SaveFailure};
mod card_input;
mod drawing;
mod features;
#[doc(hidden)]
pub use features::internal_tests as feature_tests;
mod handoff;
mod hold;
mod host;
mod menu;
mod table_scene;
mod throw_input;
pub use features::{FeatureInfo, composed_features, registered_features};

use kit_ui::input::{Button, Input as DeviceInput, Key, KeyCode, KeyPhase, Pointer, PointerPhase};
use std::collections::VecDeque;

use vellum_protocol::GameUpdate;
use vellum_protocol::protocol::SessionId;
use vellum_protocol::script::{OwnTimings, own_timings};

use app_screens::screens::{Screen, bug_report, start, testing};
use game_hud::hud::banner;
use game_play::play::Show;
use game_table::faces::FaceList;
use game_table::table::{Table, Window};
use kit_base::data::Data;
use kit_frame::frame::{self, Frame, Wake};
use kit_ui::input::{Lifecycle, Tier};
use kit_ui::layout::Layer;
use std::sync::Arc;

mod actions;
mod analytics;
mod assets;
mod idle;
mod input;
mod input_section;
mod inspect;
mod item_pickup;
mod motion;
mod nav_input;
mod navigation;
pub use navigation::Focus;
mod background;
mod own;
mod performance;
mod pickup;
mod profiles;
mod refusal;
mod result;
mod screen;
mod scrolling;
pub(crate) mod settings_story;
mod stops;
mod story;
mod update_notice;
mod viewing;
mod words;

/// The platform a host runs on, as far as the client cares: where `Cmd` in a shortcut means
/// the Command key, and where it means Control. `Handheld` is a phone or tablet, which uses
/// Control and whose operating system decides the window, which Settings reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Platform {
    Mac,
    Other,
    Handheld,
}

/// Frame capacities and host capabilities set at startup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Config {
    /// The most resolved elements a frame holds.
    pub elements: usize,
    /// The most draw records a frame holds.
    pub draws: usize,
    /// The most bytes of element names a frame holds.
    pub name_bytes: usize,
    /// The host draws a visible control over the focused field.
    pub native_text_entry: bool,
}

impl Config {
    /// Sizes for the engine's largest board, so that no frame allocates (see `frame::DRAWS`).
    pub const LARGEST: Self = Self {
        elements: frame::ELEMENTS,
        draws: frame::DRAWS,
        name_bytes: frame::NAME_BYTES,
        native_text_entry: false,
    };
}

/// The client core.
pub struct Client {
    frame: Frame,
    probe: Option<game_probe::explain::Probe>,
    stories: story::Stories,
    /// The host's window, with its layout class resolved.
    window: Window,
    /// The table and the scripts that lead it from view to view.
    show: Show,
    /// The flat layer: the screen, the sheet over it and the floats.
    layer: Layer,
    /// The registered features, their state and the open sheet route. They hold every screen's
    /// state, about 84 KB, so they are boxed: a client moved or built on the stack would
    /// otherwise take most of an iPhone main thread's 1 MB stack.
    features: Box<features::Features>,
    routes: input::Routes,
    settings: crate::settings::Settings,
    /// The session the latest view came from, which stop and concede commands name.
    session: Option<SessionId>,
    /// Timing shared by prompts and other steps the client plays itself.
    step_timings: OwnTimings,
    /// How many session views the client has been given.
    views: usize,
    /// The host's platform, which says what `Cmd` in a shortcut means.
    platform: Platform,
    /// The `now` of the latest frame: the time of every input since, which has none of its own.
    now: u64,
    wake: Wake,
    /// Whether the frame just drawn changed what an earlier part of the same frame read
    /// (`Client::settling`).
    settle: bool,
    requests: VecDeque<Request>,
    commands: VecDeque<SessionCommand>,
    tier: Tier,
    /// Whether the host has said memory is low (`Lifecycle::LowMemory`), which fixes the tier at
    /// Baseline.
    low_memory: bool,
    /// The gameplay background drawn for the game, and the one the console chose over it.
    table_scenes: table_scene::TableScenes,
    words: game_table::words::Words,
    module_words: Vec<vellum_words::ModuleWords>,
}

impl Client {
    #[must_use]
    pub fn new(data: Arc<Data>, config: Config) -> Self {
        Self::with_menu(
            data,
            config,
            app_screens::screens::start::ModeMenu::built_in(),
        )
    }

    /// Create the client with the mode descriptors offered by the app assembly.
    #[must_use]
    pub fn with_menu(
        data: Arc<Data>,
        config: Config,
        menu: &'static app_screens::screens::start::ModeMenu,
    ) -> Self {
        let window = data.profiles.resolve_window(Window::default());
        let mut layer = Layer::with_icons(data.flat, Some(game_hud::mana_icons::icon));
        if config.native_text_entry {
            layer.set_native_text_entry(|name| name != console::CONSOLE_INPUT_FIELD);
        }
        let mut frame = Frame::with_capacity(config.elements, config.draws, config.name_bytes);
        frame.labels = &game_hud::labels::GAME_LABELS;
        let table = Table::new(data, window);
        let mut features = Box::<features::Features>::default();
        features.mode_menu = menu;
        Self {
            frame,
            probe: None,
            stories: story::Stories::default(),
            window,
            show: Show::new(table),
            layer,
            features,
            routes: input::Routes::default(),
            settings: crate::settings::Settings::default(),
            session: None,
            step_timings: own_timings(),
            views: 0,
            platform: Platform::Mac,
            now: 0,
            wake: Wake::Never,
            settle: false,
            requests: VecDeque::new(),
            commands: VecDeque::new(),
            tier: Tier::Baseline,
            low_memory: false,
            table_scenes: table_scene::TableScenes::default(),
            words: game_table::words::english(),
            module_words: Vec::new(),
        }
    }

    /// Takes a session update, a pointer or key event, a new surface or another input. An
    /// input has no time of its own: what it starts begins at the `now` of the next `frame`.
    /// This is where screens are rebuilt and laid out, and where text is shaped.
    pub fn handle(&mut self, input: Input) {
        match input {
            Input::Data(data) => self.set_data(data),
            Input::DataError(_) => self.show_data_error(),
            // The session thread caught a panic while it judged a fair deal or dealt the game:
            // no view will follow, so the start screen stops waiting, as for a refused start.
            Input::Failure(Failure::GameStopped) if self.features.start_dealing() => {
                self.start_refused();
            }
            Input::Failure(failure) => self.show_failure(failure),
            Input::Update(update) => self.take_game_update(update),
            Input::Reply(Reply::Click(reply)) => self.take_click_reply(reply),
            Input::Reply(Reply::DecisionAction {
                decision,
                result: Err(_),
            }) => {
                if self.features.prompts.decision_action_rejected(decision) {
                    self.reset_refused_auto_throw();
                    self.show_screen();
                }
            }
            Input::Updating(updating) => self.set_updating(updating),
            Input::UpdateReady(ready) => self.set_update_ready(ready),
            Input::Updated(serial) => self.set_updated(serial),
            Input::UpdateAvailable(url) => self.set_update_available(url),
            Input::Version(serial) => self.set_version(serial),
            Input::Reply(Reply::PlaygroundFound(text, card)) => {
                self.update_testing(&testing::Message::Found { text, card });
                self.show_screen();
            }
            Input::Reply(Reply::PlaygroundExamples(examples)) => {
                self.update_testing(&testing::Message::Examples(examples));
                self.show_screen();
            }
            Input::Reply(Reply::PlaygroundStarted(started)) => {
                self.update_dock(&testing::dock::Message::Started(started));
                self.show_screen();
            }
            Input::Settings(settings) => self.apply_all_settings(settings),
            Input::Calibrated {
                level,
                brand,
                cores,
            } => self.take_calibration(level, brand, cores),
            // Continue is the first row of the main menu, and focus starts on it with its ring
            // shown, so that Enter or a controller's A takes the player back to their game.
            Input::SavedGame(continuable) => {
                self.features.saved_game = Some(continuable);
                self.reset_menu_focus();
                self.show_focus();
                self.show_screen();
            }
            Input::Multiplayer { rejoin, resumable } => {
                self.update_start(&start::Message::Offers { rejoin, resumable });
                self.show_screen();
            }
            Input::Lobbies(lobbies) => self.take_lobbies(lobbies),
            Input::Links(links) => self.take_links(links),
            Input::Invite(link) => self.open_invite(&link),
            Input::Agents(agents) => {
                self.update_start(&start::Message::Agents(agents, self.views == 0));
                self.show_screen();
            }
            Input::Recordings(recordings) => {
                self.update_testing(&testing::Message::Recordings(recordings));
                self.show_screen();
            }
            Input::Stories(sources) => self.set_stories(sources),
            Input::Telemetry(destination) => self.set_telemetry_destination(destination),
            Input::BugSaved(result) => {
                if self.update_bug(&bug_report::Message::Saved(result)) {
                    self.show_screen();
                }
            }
            Input::Device(event) => self.handle_device(event),
            Input::Cards(records) => self.replace_cards(&records),
            Input::MoreCards(records) => self.extend_cards(&records),
            Input::GameStarted { game, resumed, .. } => {
                self.draw_table_scene(game.as_deref());
                self.handle_game_started(resumed);
            }
            Input::GameStopped(_) => self.handle_game_stopped(),
            Input::Reply(Reply::Started(Err(_))) => self.start_refused(),
            Input::Reply(Reply::Sideboard(reply)) => self.take_sideboard_reply(reply),
            Input::ConsoleReply(reply) => self.take_console_reply(reply),
            Input::ConsoleHistory(text) => self.take_console_history(&text),
            Input::ConsoleSaves(saves) => self.take_console_saves(saves),
            Input::ConsoleSuggestion(suggestion) => self.take_console_suggestion(suggestion),
            Input::LeaveRecovery => self.leave_recovery(),
            Input::ResumeRoom => {
                self.leave_recovery();
                self.features.awaiting_room = true;
                self.commands.push_back(SessionCommand::ResumeRoom);
            }
            Input::SafeMode(enabled) => self.set_safe_mode(enabled),
            Input::ChooseTableScene(scene) => self.choose_table_scene(scene),
            Input::ResetSettings => self.reset_all_settings(),
            Input::UiReset => self.reset_ui(),
            Input::Room(room) => self.take_room(room),
            Input::Joining(state) => self.take_joining(state),
            // Any other refusal raises no notice: it is usually a stale click, which the next
            // view corrects. The host journals it (`Feed::failed`).
            Input::Reply(_) | Input::Nudge | Input::AiMove { .. } => {}
        }
        self.follow_entry();
        self.wake = Wake::Now;
    }

    fn replace_cards(&mut self, records: &vellum_protocol::card_records::CardRecords) {
        let list = FaceList::from_records(records);
        self.show.faces_mut().replace(list);
        self.features.faceless.replaced();
    }

    fn extend_cards(&mut self, records: &vellum_protocol::card_records::CardRecords) {
        self.show.faces_mut().extend_records(records);
        self.features.faceless.replaced();
    }

    fn handle_game_started(&mut self, resumed: bool) {
        self.features.console_mut().soft_lock.reset();
        self.clear_recovery_state();
        if resumed && self.views == 0 {
            self.update_start(&start::Message::Resuming);
            self.show_screen();
        }
    }

    fn handle_game_stopped(&mut self) {
        self.features.console_mut().soft_lock.reset();
        if self.features.resuming() {
            self.update_start(&start::Message::Open(Screen::Start));
            self.show_screen();
        }
        self.show_failure(Failure::GameStopped);
    }

    /// Presses and releases Escape for the mouse's Back button going down and up.
    fn back_button(&mut self, pointer: Pointer) {
        let phase = match pointer.phase {
            PointerPhase::Down => KeyPhase::Down,
            PointerPhase::Up => KeyPhase::Up,
            _ => return,
        };
        self.key(Key {
            code: KeyCode::Escape,
            phase,
            modifiers: pointer.modifiers,
        });
    }

    fn handle_device(&mut self, event: DeviceInput) {
        if self.menu_location().is_some()
            && matches!(
                event,
                DeviceInput::Surface { .. }
                    | DeviceInput::Lifecycle(Lifecycle::Focused(false) | Lifecycle::Suspended)
            )
        {
            if let Some(menu) = &mut self.features.menu {
                menu.motion.pause();
                menu.pointer = None;
            }
            self.cancel_menu_press();
            self.cancel_interaction();
        }
        match event {
            // The Back button does what Escape does. Forward, pinch, rotate and dropped files
            // reach this point and the app has no use for them: MTG Arena has none of them.
            DeviceInput::Pointer(pointer) => match pointer.button {
                Button::Back => self.back_button(pointer),
                Button::Forward => {}
                _ if matches!(pointer.phase, PointerPhase::Magnify | PointerPhase::Rotate) => {}
                _ => self.point_hiding_focus(pointer),
            },
            DeviceInput::Key(key) => self.key(key),
            DeviceInput::Nav(_) | DeviceInput::Pad(_) => self.nav_input(event),
            DeviceInput::Platform { mac, handheld } => {
                self.platform = match (mac, handheld) {
                    (_, true) => Platform::Handheld,
                    (true, false) => Platform::Mac,
                    (false, false) => Platform::Other,
                };
            }
            DeviceInput::Fullscreen(on) => self.window_mode_followed(on),
            DeviceInput::WindowSize { width, height } => self.window_size_followed(width, height),
            DeviceInput::Assets(asset) => self.asset_ready(asset),
            DeviceInput::Surface {
                size,
                scale,
                safe_area,
            } => {
                self.cancel_touch();
                self.resize(Window {
                    size_class: None,
                    size,
                    scale,
                    safe_area,
                    keyboard: self.window.keyboard,
                });
            }
            DeviceInput::Keyboard(height) => {
                let keyboard = if height.is_finite() {
                    height.max(0.0)
                } else {
                    0.0
                };
                if (self.window.keyboard - keyboard).abs() > f32::EPSILON {
                    self.resize(Window {
                        keyboard,
                        ..self.window
                    });
                }
            }
            DeviceInput::Text(_) | DeviceInput::Paste(_) => {
                if !self.console_text(&event) {
                    self.type_into(&event);
                }
            }
            DeviceInput::Tier(tier) => self.set_tier(tier),
            DeviceInput::Lifecycle(Lifecycle::LowMemory) => self.low_memory(),
            DeviceInput::Lifecycle(Lifecycle::Focused(focused)) => self.window_focused(focused),
            DeviceInput::Lifecycle(Lifecycle::Suspended) => {
                self.features.background.suspended = true;
            }
            DeviceInput::Lifecycle(Lifecycle::Resumed) => {
                self.features.background.suspended = false;
            }
            // The host handles heat and sends any resulting change as a tier input.
            DeviceInput::FileDropped { .. } | DeviceInput::Lifecycle(Lifecycle::Thermal(_)) => {}
            DeviceInput::ReduceMotion(reduced) => self.system_motion(reduced),
            DeviceInput::Language(tag) => {
                let before = self.locale();
                self.features.system_locale = crate::settings::Locale::from_language_tag(&tag);
                if self.locale() != before {
                    self.show_screen();
                }
            }
            DeviceInput::PlayerName(name) => {
                self.features.system_name = Some(name).filter(|name| !name.is_empty());
                if self.settings.name.is_none() {
                    self.show_saved_effort();
                }
            }
            DeviceInput::OpenConsole => self.open_console(),
        }
    }

    /// Applies a session update and lays out what its next frames will draw.
    fn take_game_update(&mut self, update: Box<GameUpdate>) {
        // Session numbers only grow, so a newer one is a game the client has not shown yet.
        let new_session = self.session.is_none_or(|shown| update.session > shown);
        if new_session {
            self.features.result_intro = result::Intro::default();
            self.features.result_fx = game_hud::screens::game_over::fx::ResultFx::default();
            if game_hud::screens::opening::later_match_game(&update.view) {
                self.clear_screen_input();
                self.cancel_interaction();
                self.features.reset_result();
            }
            // The first live view can precede the list of opponents. In that
            // order Start has not yet been told to expect a resumed game.
            let resuming = self.views == 0
                && !self.features.analytics().match_chosen
                && self.features.screen != Screen::Game
                && self.menu_location().is_some()
                && start::in_progress(Some(&update.view));
            self.update_start(&start::Message::NewSession { resuming });
            self.features.companion_inspected = None;
        }
        self.views += 1;
        self.show.faces_mut().sync_view(&update.view, &self.words);
        (self.features.faceless).note(self.show.faces().list(), &update.view);
        // The update keeps the session it came from, which stop and concede commands name.
        self.session = Some(update.session);
        if self.features.screen == Screen::Game && self.features.sheet.is_none() {
            // Reconciled buttons can keep their IDs when a new decision repeats their labels.
            let next = match &update.view.status {
                vellum_protocol::protocol::Status::Deciding { decision } => Some(decision.id),
                _ => None,
            };
            if self.features.prompts.decision() != next {
                self.cancel_interaction();
                self.features.catalog_focused = None;
                self.update_catalog(&game_hud::prompts::catalog::Message::Reset);
                self.layer.set_field(
                    game_hud::prompts::catalog::FIELD,
                    kit_ui::widgets::FieldState::default(),
                );
            }
        }
        self.features.prompts.finish_play(&update, &mut self.show);
        let arranged = self.show.arrange_update(update);
        let update = arranged.update();
        self.features
            .prompts
            .take_view(update, self.views, &self.show);
        self.prepare_pill(&update.view);
        self.receive_stops(update);
        // The same view sent again says nothing new happened.
        let again = self
            .show
            .latest()
            .is_some_and(|latest| latest.view == update.view);
        if !again {
            self.features.log_history.take(&update.view, &self.words);
        }
        self.features.banner(banner::Prepare {
            layer: &mut self.layer,
            view: &update.view,
            words: &self.words,
        });
        self.show.push_arranged(arranged);
        // Prepare count labels and notices before playback.
        self.prepare_counts();
        self.prepare_notices();
        let (text, glyphs) = self.layer.text_and_glyphs();
        self.show.shape_badges(text, glyphs, self.window.scale);
        self.ask_analytics(new_session);
        self.show_screen();
        self.follow_attention();
    }

    /// Takes the tier the host's rate rule chose, unless memory has run low, after which the
    /// tier stays Baseline (docs/vellum-3d.md, "Choosing a tier").
    fn set_tier(&mut self, tier: Tier) {
        if !self.low_memory && self.tier != tier {
            self.tier = tier;
            // The FPS monitor names the tier.
            self.refresh_frame_rates();
        }
    }

    /// Memory is low (docs/vellum-3d.md, "Hosts": "Low memory"): forgets every full-size face,
    /// which the renderer has freed, and draws in the Baseline tier for the rest of the session.
    fn low_memory(&mut self) {
        self.low_memory = true;
        if self.tier != Tier::Baseline {
            self.tier = Tier::Baseline;
            self.refresh_frame_rates();
        }
        self.show.faces_mut().low_memory();
    }

    /// Whether the hud's floats (the life totals, pools, pile counts and notices) show: on the
    /// game screen, including under the bug report (`table_shown`).
    fn hud_shown(&self) -> bool {
        self.features.screen == Screen::Game && self.table_shown()
    }

    /// Lays the table and the flat layer out in a window of a new size, scale or safe area.
    fn resize(&mut self, window: Window) {
        self.cancel_gesture();
        self.routes.scrolling.cancel();
        let previous_scale = self.window.scale;
        self.window = self.data().profiles.resolve_window(window);
        let window = self.layout_window();
        self.show.resize(window);
        if (previous_scale - window.scale).abs() > f32::EPSILON {
            self.restart_story();
        }
        self.layer.resize(window);
        self.place_data_error();
        self.place_failure();
        self.refresh_frame_rates();
        self.show_gear();
        self.prepare_resized();
        if self.show.badges_mut().shaped() {
            let glyphs = self.layer.glyphs_mut();
            (self.show.badges_mut()).rescale(window.scale, glyphs);
        }
        // A new size builds a shown screen again, which places its shown objects too: a phone's
        // screens span the window, which the keyboard shortens. Before anything is shown, as at
        // the host's first surface, the first update or the agents build it.
        if self.layer.showing() || self.features.screen == Screen::Gallery {
            self.show_screen();
        } else {
            self.place_shown();
        }
        // The system keyboard shortens a phone's window after a field takes the focus.
        self.reveal_edited();
    }
}
