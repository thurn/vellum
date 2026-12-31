//! Mounts the start screen and carries out the commands and requests of its new-game form.

use app_screens::failure::Failure;
use app_screens::screens::analytics::Message as AnalyticsMessage;
use app_screens::screens::start::{self, StartScreen};
use app_screens::screens::{Screen, start::menu::Page, tools::Tool};
use game_hud::art::spinner;
use glam::Vec2;
use kit_ui::element::{Element, Shown, floats, holder};
use kit_ui::layout::FloatLook;
use kit_ui::widgets::FieldState;
use kit_ui::widgets::amethyst::{PROGRESS_SPINNER, PROGRESS_SPINNER_SIZE};

use super::{Client, Features, Mounted, SessionCommand, ViewInputs};
use crate::client::menu::invite_code;
use crate::client::{JoinFailure, JoinState};
use crate::command::OpenRoom;
use app_screens::links::PeerLink;
use std::sync::Arc;
use vellum_protocol::SessionError;
use vellum_protocol::multiplayer::{LobbyOffer, RoomState, RoomView};

impl Client {
    /// Whether the start screen's dealing progress card is showing its turning spinner.
    pub(in crate::client) fn dealing_spinner_turning(&self) -> bool {
        self.features.screen == Screen::Start
            && self.features.sheet.is_none()
            && self.features.failure.is_none()
            && self.features.start_dealing()
            && matches!(self.menu_page(), Some(Page::Format(_)))
    }

    /// Shows, hides and turns the spinner on the dealing progress card for the frame at `now`.
    /// Like the update notice spinner, it asks for frames through `Client::display_wake` so it
    /// never keeps a story or test from coming to rest.
    pub(in crate::client) fn place_dealing_spinner(&mut self, now: u64) {
        if !self.dealing_spinner_turning() {
            if self.features.dealing_spinner_since.take().is_some() {
                self.layer.float(floats::DEALING_SPINNER, None);
            }
            return;
        }
        let since = *self.features.dealing_spinner_since.get_or_insert_with(|| {
            self.layer
                .float(floats::DEALING_SPINNER, Some(dealing_ring()));
            now
        });
        let Some(rect) = self
            .layer
            .screen_element(PROGRESS_SPINNER)
            .and_then(|id| self.layer.element_rect(id))
        else {
            return;
        };
        let turn = self.data().hud.thinking.turn_ns();
        let turns = (now.saturating_sub(since) as f32 / turn).fract();
        self.layer.set_float_look(
            floats::DEALING_SPINNER,
            FloatLook {
                point: Vec2::new(rect.x + rect.width * 0.5, rect.y + rect.height * 0.5),
                anchor: Vec2::splat(0.5),
                scale: PROGRESS_SPINNER_SIZE / spinner::SIZE,
                icon_progress: turns,
                ..FloatLook::default()
            },
        );
    }

    pub(in crate::client) fn take_lobbies(&mut self, lobbies: Vec<LobbyOffer>) {
        if super::update::<StartScreen>(self, &start::Message::Lobbies(lobbies)) {
            self.show_screen();
        }
    }

    pub(in crate::client) fn take_links(&mut self, links: Vec<PeerLink>) {
        if super::update::<StartScreen>(self, &start::Message::Links(links)) {
            self.show_screen();
        }
    }

    /// Ends the join in progress, if there is one, leaving its invite in the field, and says
    /// whether there was one.
    pub(in crate::client) fn end_join(&mut self) -> bool {
        if !self.features.connecting() {
            return false;
        }
        self.update_start(&start::Message::JoinEnded);
        self.features.awaiting_room = false;
        self.features.joining_invite = None;
        self.rewatch_lobbies();
        self.show_screen();
        true
    }

    /// Takes how a join in progress stands. The press that started it already drew
    /// `Connecting…`, and Cancel already ended it, so only a failure changes the page. A
    /// failure of a join the player has since canceled says nothing.
    pub(in crate::client) fn take_joining(&mut self, state: JoinState) {
        let JoinState::Failed(failure) = state else {
            return;
        };
        if self.end_join() {
            self.show_failure(match failure {
                JoinFailure::BadInvite => Failure::BadInvite,
                JoinFailure::Offline => Failure::Offline,
                JoinFailure::NoAnswer => Failure::NoAnswer,
            });
        }
    }

    fn rewatch_lobbies(&mut self) {
        if self.menu_page() == Some(Page::Multiplayer) {
            self.update_start(&start::Message::WatchLobbies(true));
        }
    }

    /// What the start screen can offer beside each deck.
    pub(crate) fn take_supplements(&mut self, catalog: Arc<start::SupplementCatalog>) {
        self.update_start(&start::Message::Supplement(
            start::SupplementMessage::Catalog(catalog),
        ));
        self.show_screen();
    }

    /// The session refused the game the start screen asked for. No view will follow, so the
    /// start screen stops waiting for one and comes back, if the player had already been taken
    /// to the game screen, and the failure notice says the game could not start.
    pub(crate) fn start_refused(&mut self, error: Option<SessionError>) {
        let reason = match error {
            Some(SessionError::Deck { reason }) => Some(reason),
            _ => None,
        };
        self.features.awaiting_room = false;
        self.update_analytics(AnalyticsMessage::MatchChosen(false));
        self.update_start(&start::Message::StartRefused(reason));
        self.features.screen = Screen::Start;
        self.show_failure(Failure::GameNotStarted);
        self.show_screen();
    }
}

impl Client {
    /// Shows the room of a game with several human players as it changed. A newly gathering
    /// room—or one the player just asked to open, join or resume—takes a player on the
    /// Multiplayer pages or the main menu to its card without discarding the menu's parent
    /// stack. Later updates to a room that is already gathering leave the current menu page
    /// alone so background updates never pop `Page::Room` over a page the host backed out to.
    /// When the room's game has started and its first view is already here, the player goes
    /// to the table; otherwise that view takes them there (`start::Message::Room`).
    pub(crate) fn take_room(&mut self, room: RoomView) {
        // The host confirms the invite with its room. The field may have been edited while
        // the connection was pending, so clear it only if it still names that invite.
        let confirmed = invite_code(&room.invite);
        // A guest's room, or this app's own when its invite was the one typed, ends the join.
        // Another update of a room this app hosts leaves it going.
        let joined = room.you != 0
            || !confirmed.is_empty() && self.features.joining_invite.as_deref() == Some(confirmed);
        if joined {
            self.update_start(&start::Message::JoinEnded);
        }
        if !confirmed.is_empty() && self.features.joining_invite.as_deref() == Some(confirmed) {
            self.features.joining_invite = None;
            if invite_code(&self.layer.fields().get(start::INVITE).text) == confirmed {
                self.layer.set_field(start::INVITE, FieldState::default());
                self.update_start(&start::Message::Invite(String::new()));
            }
        }
        let was_gathering = self.features.room_gathers();
        // The game table also uses the room to show who is away.
        self.features.room.set(room.clone());
        let session = match room.state {
            RoomState::Playing { session } => Some(session),
            RoomState::Gathering | RoomState::Over => None,
        };
        self.update_start(&start::Message::Room(start::RoomMessage::Shown(room)));
        if session.is_some() && session == self.session && self.features.start_dealing() {
            self.update_start(&start::Message::NewSession { resuming: false });
        }
        let requested =
            !self.features.connecting() && std::mem::take(&mut self.features.awaiting_room);
        let page = self.menu_page();
        if (requested || !was_gathering)
            && self.features.room_gathers()
            && self.features.screen == Screen::Start
            && self.features.sheet.is_none()
            && matches!(
                page,
                None | Some(Page::Home | Page::Multiplayer | Page::HostGame | Page::MoreHostGame)
            )
        {
            self.enter_room(requested);
        }
        self.show_screen();
    }
}

impl Features {
    /// Whether a room of a game with several human players is open and not playing its game.
    pub fn room_gathers(&self) -> bool {
        (self.state_of::<StartScreen>().room())
            .is_some_and(|room| !matches!(room.state, RoomState::Playing { .. }))
    }

    /// The active tool stays in the return path while its replay covers the menu.
    pub(in crate::client) fn tool(&self) -> Option<Tool> {
        match self.menu.as_ref()?.page {
            Page::Tool(tool) => Some(tool),
            _ => None,
        }
    }

    /// Whether the Multiplayer page is joining a game.
    pub fn connecting(&self) -> bool {
        self.state_of::<StartScreen>().connecting()
    }

    /// The start screen's new-game form as the player has set it.
    pub fn start_form(&self) -> start::Form {
        self.state_of::<StartScreen>().form(self.mode_menu)
    }

    pub fn resuming(&self) -> bool {
        self.state_of::<StartScreen>().resuming()
    }

    /// Whether the start screen waits for a fair deal's game to start.
    pub fn start_dealing(&self) -> bool {
        self.state_of::<StartScreen>().dealing()
    }

    /// Whether a deck dropdown or Amethyst gallery popup on the start screen is open.
    pub fn start_dropdown_open(&self) -> bool {
        self.state_of::<StartScreen>().has_open_popup()
    }
}

impl Mounted for StartScreen {
    fn mounted_view<'a>(features: &'a mut Features, inputs: ViewInputs<'_>) -> Option<&'a Element> {
        let has_recordings = inputs.start?;
        let in_progress = start::in_progress(inputs.view);
        let saved_game = features.saved_game.clone().filter(|_| !in_progress);
        let page = features.menu.as_ref()?.page;
        let build = start::menu::Build {
            version: features.update_notice.version,
            uninstall: features.uninstall,
            commit: features.settings_state().short_commit(),
        };
        let update_notice = features.update_notice.showing()
            && features.sheet.is_none()
            && features.failure.is_none();
        let menu = features.mode_menu;
        Some(features.slot::<Self>().view(start::Inputs {
            page,
            menu,
            build,
            tooltip: inputs.hud.data.flat.tooltip,
            window: inputs.window,
            column: inputs.profile.screen_column(),
            in_progress,
            saved_game: saved_game.as_ref(),
            session: inputs.session.filter(|_| in_progress),
            has_recordings,
            always_relay: inputs.settings.always_relay,
            update_notice,
            fields: inputs.fields,
            words: inputs.hud.words,
        }))
    }

    fn command(client: &mut Client, command: Self::Command) {
        let cancel = matches!(command, start::Command::CancelJoin);
        if cancel {
            client.features.awaiting_room = false;
            client.features.joining_invite = None;
        }
        if matches!(
            command,
            start::Command::Join { .. }
                | start::Command::OpenRoom { .. }
                | start::Command::Rejoin { .. }
                | start::Command::ResumeHosted
        ) {
            client.update_start(&start::Message::WatchLobbies(false));
        }
        if matches!(
            command,
            start::Command::Continue
                | start::Command::Join { .. }
                | start::Command::OpenRoom { .. }
                | start::Command::Rejoin { .. }
                | start::Command::ResumeHosted
        ) {
            client.features.awaiting_room = true;
            client.features.joining_invite = match &command {
                start::Command::Join { invite, .. } => Some(invite_code(invite).to_owned()),
                _ => None,
            };
        }
        // Any game the player goes to replaces what Continue offered, which the session
        // offers again once it is worth going back to.
        if matches!(
            command,
            start::Command::Continue
                | start::Command::Join { .. }
                | start::Command::OpenRoom { .. }
                | start::Command::Rejoin { .. }
                | start::Command::ResumeHosted
                | start::Command::Start(_)
        ) {
            client.features.saved_game = None;
        }
        let command = match command {
            start::Command::Concede(session) => SessionCommand::Concede(session),
            start::Command::Continue => SessionCommand::Resume,
            start::Command::WatchLobbies(watch) => SessionCommand::WatchLobbies(watch),
            start::Command::Join { invite, name } => SessionCommand::Join { invite, name },
            start::Command::OpenRoom {
                format,
                seats,
                options,
                deck,
                name,
            } => SessionCommand::OpenRoom(OpenRoom {
                options,
                format: Some(format.id().to_owned()),
                seats,
                deck,
                name,
            }),
            start::Command::Rejoin { name } => SessionCommand::Rejoin { name },
            start::Command::ResumeHosted => SessionCommand::ResumeRoom,
            start::Command::Room(command) => room_command(command),
            start::Command::CancelJoin => SessionCommand::CancelJoin,
            start::Command::Start(request) => {
                client.update_analytics(AnalyticsMessage::MatchChosen(true));
                SessionCommand::Start(request)
            }
        };
        client.commands.push_back(command);
        // The search for open games stopped for the join; the page that stays looks again.
        if cancel {
            client.rewatch_lobbies();
        }
    }

    fn request(client: &mut Client, request: Self::Request) -> bool {
        match request {
            start::Request::ConfirmReplacement => {
                client.reset_menu_focus();
                true
            }
            start::Request::Menu(action) => client.navigate_menu(action),
            start::Request::Open(screen) => {
                if client.menu_page() == Some(Page::DeveloperTools) {
                    match screen {
                        Screen::Gallery => return client.navigate_menu(Tool::Stories.visit()),
                        Screen::Testing => return client.navigate_menu(Tool::Scenarios.visit()),
                        _ => {}
                    }
                }
                client.open_destination(screen);
                client.change_sheet(None)
            }
            start::Request::AwaitGame => {
                if client.features.screen == Screen::Game {
                    client.features.screen = Screen::Start;
                }
                client.prepare_menu();
                true
            }
            start::Request::EnterGame => {
                client.features.awaiting_room = false;
                client.features.screen = Screen::Game;
                client.change_sheet(None)
            }
            start::Request::ResumeGame => {
                client.features.awaiting_room = false;
                if client.features.menu.take().is_some() {
                    client.change_sheet(None);
                }
                client.features.screen = Screen::Game;
                true
            }
            start::Request::SaveName(name) => {
                client.save_name(name);
                false
            }
            start::Request::ShareInvite(link) => {
                // A layout with a screen column (a phone's) shares the link through the share
                // sheet, as the card's Share button says, and any other copies it.
                let column = client.show.table().profile().screen_column().is_some();
                client.requests.push_back(if column {
                    crate::command::Request::ShareText(link)
                } else {
                    crate::command::Request::Copy(link)
                });
                false
            }
            start::Request::SaveEffort(level) => {
                client.save_own_effort(level);
                false
            }
        }
    }
}

/// The name of the turning spinner float shown on the dealing progress card.
pub const DEALING_SPINNER_NAME: &str = "dealing spinner";

/// The spinner at the size of its artwork, which its float scales down to `PROGRESS_SPINNER_SIZE`.
fn dealing_ring() -> Element {
    let mut ring = holder()
        .name(DEALING_SPINNER_NAME)
        .width(spinner::SIZE)
        .height(spinner::SIZE)
        .passes(true);
    ring.shows = Some(Shown::Layers(spinner::menu_artwork()));
    ring
}

/// The session command a press on the room's card gives.
fn room_command(command: start::RoomCommand) -> SessionCommand {
    match command {
        start::RoomCommand::AddSeat { agent } => SessionCommand::AddSeat { agent },
        start::RoomCommand::RemoveSeat(seat) => SessionCommand::RemoveSeat(seat),
        start::RoomCommand::Rename(name) => SessionCommand::Rename(name),
        start::RoomCommand::Start => SessionCommand::StartRoom,
        start::RoomCommand::PlayAgain => SessionCommand::PlayAgain,
        start::RoomCommand::Deck(deck) => SessionCommand::PickDeck(deck),
        start::RoomCommand::Supplement(lists) => SessionCommand::PickSupplement(lists),
        start::RoomCommand::Ready(ready) => SessionCommand::Ready(ready),
        start::RoomCommand::Leave => SessionCommand::LeaveRoom,
    }
}
