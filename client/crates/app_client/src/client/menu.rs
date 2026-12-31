//! Navigation inside Start, and inside the game menu and Settings over a game. The retained layout supplies the
//! full focus order, including rows which scroll out of the frame. The page, its
//! sheet and a dropdown each have their own return position.

mod handoff;
mod input;

use app_screens::screens::start;
use app_screens::screens::start::menu::{BODY, MenuAction, Page};
use app_screens::screens::{Screen, Sheet, tools::Tool};
use glam::Vec2;
use kit_frame::frame::{ElementId, Role};
use kit_ui::element::Action;
use kit_ui::layout::{FocusStop, Layer};

use super::Client;

const INVITE_SCHEME: &str = "vellum://j/";
const INVITE_LINK: &str = "https://playvellum.com/j#";
/// The website's privacy policy, `data/site/privacy.html`.
const PRIVACY_POLICY: &str = "https://www.playvellum.com/privacy.html";

/// Identifies an invite in either of its link forms or as a bare code.
pub(super) fn invite_code(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix(INVITE_LINK)
        .or_else(|| text.strip_prefix(INVITE_SCHEME))
        .unwrap_or(text)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Location {
    Start(Page),
    /// A card sheet over the game: the game menu, or the Settings card that it opens.
    Game(Sheet),
}

pub(super) struct Menu {
    pub page: Page,
    /// An automatically focused search accepts typing immediately. Only an
    /// actual edit or a pointer press gives Cancel a text entry to dismiss.
    pub(super) editing_tool: Option<ElementId>,
    parents: Vec<(Page, Position)>,
    arriving: Option<Position>,
    reset_focus: bool,
    covered: Option<Position>,
    /// Where focus was on the game menu when Settings or the bug report covered it.
    game_covered: Option<Position>,
    popup: Option<Position>,
    stops: Vec<FocusStop>,
    press: Option<input::Press>,
    pub motion: kit_fx::effects::menu::Motion,
    pub pointer: Option<Vec2>,
    /// The last page change went back to a parent page, so the page exchange settles in the
    /// reverse direction (`Layer::exchange_menu`).
    pub(super) returning: bool,
}

/// Retained IDs survive a resize. A remount can replace them and changing
/// language can rename a button, so keep the action too. The top of this
/// control anchors scrolling even when the preceding rows grow or shrink.
#[derive(Default)]
pub(super) struct Position {
    id: Option<ElementId>,
    action: Option<Action>,
    name: Option<String>,
    semantic: Option<String>,
    index: Option<usize>,
    top: Option<f32>,
}

impl Menu {
    fn back(&mut self) -> bool {
        let Some((page, position)) = self.parents.pop() else {
            return false;
        };
        self.page = page;
        self.arriving = Some(position);
        true
    }

    fn position(&self, layer: &Layer) -> Position {
        let Some(id) = layer.focused() else {
            return Position::default();
        };
        let index = self.stops.iter().position(|stop| stop.id == id);
        let top = index.and_then(|at| {
            let (area, y) = self.stops[at].area?;
            Some(y - layer.scroll_offset(area)?.y)
        });
        Position {
            id: Some(id),
            semantic: None,
            action: layer.press_of(id).cloned(),
            name: layer
                .name_of(id)
                .filter(|name| !name.is_empty())
                .map(str::to_owned),
            index,
            top,
        }
    }

    fn restore(&self, layer: &mut Layer, position: &Position) {
        let find = |id: ElementId| self.stops.iter().find(|stop| stop.id == id);
        let target = position
            .id
            .and_then(find)
            .or_else(|| {
                let key = position.semantic.as_deref()?;
                self.stops
                    .iter()
                    .find(|stop| handoff::control(layer, stop.id) == Some(key))
            })
            .or_else(|| {
                let action = position.action.as_ref()?;
                self.stops
                    .iter()
                    .find(|stop| layer.press_of(stop.id) == Some(action))
            })
            .or_else(|| find(layer.screen_element(position.name.as_deref()?)?))
            .or_else(|| {
                // Disabling Save must not focus the preceding text field
                // and reopen the keyboard. Prefer the closest other action.
                position.action.as_ref()?;
                let index = position.index?;
                self.stops
                    .iter()
                    .enumerate()
                    .filter(|(_, stop)| layer.press_of(stop.id).is_some())
                    .min_by_key(|(at, _)| at.abs_diff(index))
                    .map(|(_, stop)| stop)
            })
            .or_else(|| {
                self.stops
                    .get(position.index?.min(self.stops.len().saturating_sub(1)))
            })
            .or_else(|| self.stops.iter().find(|stop| stop.area.is_some()))
            // A detail page can have only Close and a footer. On a
            // confirmation the first footer action is the safe answer.
            .or_else(|| self.stops.iter().find(|stop| stop.group.is_some()))
            .or_else(|| self.stops.first());
        layer.focus(target.map(|stop| stop.id));
        if let Some(stop) = target {
            if let Some((area, y)) = stop.area {
                if let Some(top) = position.top.filter(|_| {
                    position
                        .semantic
                        .as_deref()
                        .is_none_or(|key| handoff::control(layer, stop.id) == Some(key))
                }) {
                    layer.set_scroll_offset(area, Vec2::new(0.0, y - top));
                } else if position.id.is_none() {
                    layer.set_scroll_offset(area, Vec2::ZERO);
                }
            }
            layer.reveal(stop.id);
        }
    }
}

impl Client {
    /// Use the same page and Back path for a direct open, a returning
    /// session and a visit through the menu. The host can send a game
    /// before any menu is mounted.
    pub(super) fn begin_menu(&mut self, page: Page) {
        if self.mouse().is_none() {
            self.show_focus();
        }
        let mut menu = Menu {
            editing_tool: None,
            page,
            parents: Vec::new(),
            arriving: Some(Position::default()),
            reset_focus: false,
            covered: None,
            game_covered: None,
            popup: None,
            stops: Vec::new(),
            press: None,
            motion: kit_fx::effects::menu::Motion::default(),
            pointer: None,
            returning: false,
        };
        menu.path_to(page, self.features.mode_menu);
        self.features.menu = Some(menu);
    }

    /// Navigates to `Page::Room`, preserving the current menu's parent stack when the player
    /// is navigating from a menu page. When no menu is mounted, or when a room arrives on
    /// Home without a user-initiated command, falls back to `begin_menu(Page::Room)`.
    pub(super) fn enter_room(&mut self, from_command: bool) {
        if let Some(parent) = self.menu_page()
            && (from_command || parent != Page::Home)
            && let Some(menu) = &mut self.features.menu
        {
            if menu.page != Page::Room {
                menu.parents.push((parent, menu.position(&self.layer)));
                menu.page = Page::Room;
                menu.arriving = Some(Position::default());
                menu.returning = false;
                menu.editing_tool = None;
                self.features.screen = Screen::Start;
            }
            return;
        }
        self.begin_menu(Page::Room);
    }

    /// Opens the Multiplayer page with the code of a `vellum://j/<code>` link in its Join game
    /// field. A link that is not of that form is put in the field as it is. A game on screen
    /// keeps the screen, and the code waits in the field.
    pub(super) fn open_invite(&mut self, link: &str) {
        let link = link.trim();
        let code = link
            .strip_prefix(INVITE_SCHEME)
            .unwrap_or(link)
            .trim_end_matches('/');
        let caret = u32::try_from(code.len()).unwrap_or(u32::MAX);
        self.layer.set_field(
            start::INVITE,
            kit_ui::widgets::FieldState {
                text: code.to_owned(),
                caret,
                ..Default::default()
            },
        );
        self.update_start(&start::Message::Invite(code.to_owned()));
        // Reopening the same page would move focus from the invite field to the
        // first menu item before the host could receive the replacement code.
        if !self.game_in_progress()
            && self.features.sheet.is_none()
            && self.menu_page() != Some(Page::Multiplayer)
        {
            self.features.screen = Screen::Start;
            self.begin_menu(Page::Multiplayer);
        }
        self.show_screen();
    }

    pub(super) fn prepare_menu(&mut self) {
        if self.features.menu.is_some() {
            return;
        }
        let page = match self.features.screen {
            Screen::Start if self.game_in_progress() => Page::SinglePlayer,
            Screen::Start if self.features.room_gathers() => Page::Room,
            Screen::Start => Page::Home,
            Screen::Gallery => Page::Tool(Tool::Stories),
            Screen::Testing => Page::Tool(Tool::Scenarios),
            // The game menu's and Settings' cards share the menu's motion and navigation.
            Screen::Game
                if matches!(
                    self.features.sheet,
                    Some(Sheet::Analytics | Sheet::GameMenu | Sheet::Settings)
                ) =>
            {
                Page::SinglePlayer
            }
            Screen::Game => return,
        };
        self.begin_menu(page);
    }

    pub(super) fn open_destination(&mut self, screen: Screen) {
        let from = self.features.screen;
        // A replay and a playground example cover their tool. The ordinary
        // New Game action after a match has no tool to return to.
        if from == Screen::Game
            && screen == Screen::Start
            && let Some(tool) = self.features.tool()
        {
            self.features.screen = tool.screen();
            return;
        }
        self.features.screen = screen;
        match screen {
            Screen::Start if self.game_in_progress() => self.begin_menu(Page::SinglePlayer),
            // After a hosted game, the room is where its players gather again.
            Screen::Start if self.features.room_gathers() => self.begin_menu(Page::Room),
            Screen::Start => self.begin_menu(Page::Home),
            Screen::Gallery => self.begin_menu(Page::Tool(Tool::Stories)),
            Screen::Testing => self.begin_menu(Page::Tool(Tool::Scenarios)),
            Screen::Game => self.prepare_menu(),
        }
    }

    /// The start page contributes to the identity of the displayed screen.
    /// A game or tool can cover the menu without taking its presentation.
    pub(super) fn menu_page(&self) -> Option<Page> {
        self.features
            .menu
            .as_ref()
            .filter(|menu| {
                self.features.screen == menu.page.screen()
                    || self.features.sheet == Some(Sheet::Analytics)
            })
            .map(|menu| menu.page)
    }

    pub(super) fn menu_location(&self) -> Option<Location> {
        if let Some(page) = self.menu_page() {
            return Some(Location::Start(page));
        }
        let sheet = self
            .features
            .sheet
            .filter(|sheet| matches!(sheet, Sheet::GameMenu | Sheet::Settings))?;
        (self.features.screen == Screen::Game && self.features.menu.is_some())
            .then_some(Location::Game(sheet))
    }

    pub(super) fn update_lobby_watch(
        &mut self,
        previous: Option<Location>,
        shown: Option<Location>,
    ) {
        let multiplayer = Some(Location::Start(Page::Multiplayer));
        if (previous == multiplayer) != (shown == multiplayer) {
            if shown != multiplayer {
                self.update_start(&start::Message::LeftMultiplayer);
            }
            // A page reached while joining, by Continue, searches once the join ends.
            let watch = shown == multiplayer && !self.features.connecting();
            self.update_start(&start::Message::WatchLobbies(watch));
        }
    }

    /// A dialog or a new page of results starts at its first control,
    /// even if focus was at the end of the previous list.
    pub(super) fn reset_menu_focus(&mut self) {
        if let Some(menu) = &mut self.features.menu {
            menu.reset_focus = true;
            menu.press = None;
        }
    }

    /// The installed desktop host can remove the game after the window closes.
    pub fn set_uninstall_available(&mut self, available: bool) {
        use start::menu::Uninstall;
        self.features.uninstall = if !available {
            None
        } else if cfg!(target_os = "macos") {
            Some(Uninstall::Mac)
        } else if cfg!(windows) {
            Some(Uninstall::Windows)
        } else if cfg!(target_os = "linux") {
            Some(Uninstall::Linux)
        } else {
            None
        };
    }

    /// Asks the host to open the privacy policy in the browser. The page the player is on stays
    /// as it is.
    pub(super) fn open_privacy_policy(&mut self) {
        self.requests
            .push_back(crate::command::Request::OpenUrl(PRIVACY_POLICY.to_owned()));
        self.wake = kit_frame::frame::Wake::Now;
    }

    pub(super) fn navigate_menu(&mut self, action: MenuAction) -> bool {
        if self.features.sheet.is_some() {
            return false;
        }
        let Some(parent) = self.menu_page() else {
            return false;
        };
        self.features.awaiting_room = false;
        // Closing a replacement setup returns to the match without conceding.
        if parent == Page::SinglePlayer && action == MenuAction::Back && self.game_in_progress() {
            self.features.screen = Screen::Game;
            return true;
        }
        if action == MenuAction::Uninstall {
            if let Page::ConfirmUninstall(uninstall) = parent
                && self.features.uninstall == Some(uninstall)
                && !self.quit_pending()
            {
                self.requests.push_back(crate::command::Request::Uninstall);
            }
            return false;
        }
        if action == MenuAction::PrivacyPolicy {
            if parent == Page::About {
                self.open_privacy_policy();
            }
            return false;
        }
        if action == MenuAction::Quit {
            if parent == Page::Home && !self.quit_pending() {
                self.requests.push_back(crate::command::Request::Quit);
            }
            return false;
        }
        let Some(menu) = &mut self.features.menu else {
            return false;
        };
        match action {
            MenuAction::Visit(page) => {
                if let Page::ConfirmUninstall(uninstall) = page
                    && self.features.uninstall != Some(uninstall)
                {
                    return false;
                }
                let tool = matches!(page, Page::Tool(tool) if tool.opens_from(parent));
                let modes = self.features.mode_menu;
                let selector = match (parent, page) {
                    (Page::SinglePlayer, Page::MoreSinglePlayer)
                    | (Page::HostGame, Page::MoreHostGame) => !modes.more.is_empty(),
                    (Page::SinglePlayer, Page::Format(mode)) => modes.primary.contains(&mode),
                    (Page::MoreSinglePlayer, Page::Format(mode)) => modes.more.contains(&mode),
                    _ => false,
                };
                if !tool
                    && !selector
                    && !matches!(
                        (parent, page),
                        (
                            Page::Home,
                            Page::SinglePlayer | Page::Multiplayer | Page::About,
                        ) | (Page::SinglePlayer, Page::Draft)
                            | (Page::Multiplayer, Page::HostGame)
                            | (Page::Format(_) | Page::Room, Page::Supplements)
                            | (
                                Page::About,
                                Page::DeveloperTools | Page::Amethyst | Page::ConfirmUninstall(_)
                            )
                            | (Page::DeveloperTools, Page::DeveloperSettings)
                            | (Page::Amethyst, Page::AmethystTopic(_))
                    )
                {
                    return false;
                }
                menu.parents.push((parent, menu.position(&self.layer)));
                menu.page = page;
                menu.arriving = Some(Position::default());
                menu.returning = false;
            }
            MenuAction::Back => {
                if !menu.back() {
                    return false;
                }
                menu.returning = true;
            }
            MenuAction::Quit | MenuAction::Uninstall | MenuAction::PrivacyPolicy => unreachable!(),
        }
        menu.editing_tool = None;
        self.features.screen = menu.page.screen();
        true
    }

    /// Remember the previous layout before a sheet or another screen replaces it.
    pub(super) fn leaving_menu(&mut self) -> Option<Position> {
        let (_, sheet, previous) = self.features.shown;
        let next = self.menu_location();
        let menu = self.features.menu.as_mut()?;
        if self.features.sheet == Some(Sheet::Analytics) && self.features.sheet != sheet {
            menu.press = None;
            return None;
        }
        let old = menu.position(&self.layer);
        if previous != next || sheet != self.features.sheet {
            menu.press = None;
        }
        if let Some(Location::Game(from)) = previous {
            if next != previous {
                // Settings or the bug report covers the game menu, and closes back to it.
                if from == Sheet::GameMenu {
                    menu.game_covered = self.features.sheet.is_some().then_some(old);
                }
                return None;
            }
            return Some(old);
        }
        if matches!(previous, Some(Location::Start(_))) {
            if sheet.is_none()
                && (self.features.sheet.is_some() || !matches!(next, Some(Location::Start(_))))
            {
                menu.covered = Some(old);
                return None;
            }
            return Some(old);
        }
        None
    }

    /// Called after layout, before drawing. A popup takes precedence over its
    /// page and owns input until it closes.
    pub(super) fn restore_menu_position(&mut self, previous: Option<Position>) {
        if self.menu_location().is_none() {
            return;
        }
        let Some(menu) = &mut self.features.menu else {
            return;
        };
        menu.stops = self.layer.focus_stops(true, |element| {
            element.name == BODY
                || element.name == kit_ui::widgets::amethyst::FOOTER
                || element.name == app_screens::failure::NOTICE
                || element.name == super::update_notice::NOTICE
                || element.role == Role::Custom("section")
        });
        let popup = self.layer.menu_open();
        let game = self.features.screen == Screen::Game;
        let entered = if std::mem::take(&mut menu.reset_focus) {
            Some(Position::default())
        } else if game && self.features.sheet == Some(Sheet::GameMenu) {
            menu.game_covered.take()
        } else if self.features.screen == menu.page.screen() {
            menu.arriving.take().or_else(|| {
                if self.features.sheet.is_none() {
                    menu.covered.take()
                } else {
                    None
                }
            })
        } else {
            None
        };
        if popup && menu.popup.is_none() {
            menu.popup = previous;
            menu.press = None;
            self.reveal_layer_focus();
        } else if let Some(position) =
            entered.or_else(|| (!popup).then(|| menu.popup.take()).flatten())
        {
            menu.press = None;
            menu.restore(&mut self.layer, &position);
        } else if let Some(position) = previous {
            if position.id.is_some() && position.index.is_some() {
                menu.restore(&mut self.layer, &position);
            }
        } else {
            menu.restore(&mut self.layer, &Position::default());
        }
        if self.focus_shown() && self.features.sheet.is_none() {
            self.layer.focus_tip();
        }
    }
}
