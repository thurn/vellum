//! Showing the flat layer's screen or sheet and assembling its mounted views.

mod corner;
mod inputs;

use vellum_protocol::protocol::Status;

use super::Client;
use super::features::Placement;
use super::viewing::Mulligan;

use crate::command::Request;
use app_screens::screens::{self, Screen, ScreenIn, Sheet, bug_report};
use game_hud::hud::inspector::Message as Inspect;
use game_hud::hud::placement_scene::PlacementScene;
use game_hud::screens::game::Furniture;
use kit_ui::element::Element;

/// The screen, sheet and menu location the client shows (`Features::shown`).
type Shown = (Screen, Option<Sheet>, Option<super::menu::Location>);

struct MountedViews {
    sheet: Option<Element>,
    /// The sheet the bug report opened over, drawn under the report.
    over: Option<Element>,
    screen: Option<Element>,
    log: Option<Element>,
    result: Option<Element>,
    tools: Option<Element>,
}

impl Client {
    /// A new screen or sheet invalidates the previous gesture and inspection.
    pub(super) fn clear_screen_input(&mut self) {
        self.cancel_gesture();
        self.routes.scrolling.cancel();
        self.routes.row_focus = None;
        self.cancel_touch();
        self.features.inspect(&Inspect::Pin(None));
        self.features.companion_inspected = None;
    }

    /// Whether `sheet` takes the place of the screen as a menu card, the sheet the bug report
    /// opened over, and whether the screen under them shows. The report over Settings or the
    /// game menu captures that sheet, not the screen under it.
    fn layers(&self, sheet: Option<Sheet>) -> (bool, Option<Sheet>, bool) {
        let card = sheet == Some(Sheet::Analytics) && self.features.menu.is_some();
        let over = self.features.bug_over.filter(|_| self.bug_open());
        let under_visible = !card
            && over.is_none()
            && !matches!(
                sheet,
                Some(Sheet::Settings | Sheet::Analytics | Sheet::GameMenu)
            );
        (card, over, under_visible)
    }

    /// The game screen `under` with the Propose Shortcut modal over it while the modal is open:
    /// a modal takes every press only among the screen's top-level children.
    fn over_shortcut(&self, under: Option<Element>, input: &ScreenIn<'_>) -> Option<Element> {
        let modal = (self.features.screen == Screen::Game)
            .then(|| game_hud::prompts::bar::shortcut_modal(&input.hud()))
            .flatten();
        match (under, modal) {
            (Some(screen), Some(modal)) => Some(screen.child(modal)),
            (under, _) => under,
        }
    }

    /// Rebuilds the flat layer's screen, or the sheet open over it, from what the client holds
    /// now, and asks the host for the music it calls for if that has changed.
    pub(super) fn show_screen(&mut self) {
        self.prepare_menu();
        self.sync_failure();
        self.load_pending_story();
        // The element a gesture began on is gone with the screen or sheet it was on.
        let sheet = self.features.sheet;
        let shown = (self.features.screen, sheet, self.menu_location());
        let previous = self.features.shown;
        self.update_lobby_watch(previous.2, shown.2);
        let exchange = self.menu_exchange(previous, shown);
        let menu_position = self.leaving_menu();
        if self.features.shown != shown {
            self.features.shown = shown;
            self.refresh_frame_rates();
            self.clear_screen_input();
        }
        self.features.inspect(&Inspect::Invalidate);
        self.refresh_screen_state();
        let (card, over, under_visible) = self.layers(sheet);
        let mut furniture = self.game_furniture(under_visible);
        let placement_scene = self.placement_scene();
        let MountedViews {
            sheet: sheet_view,
            over: over_view,
            screen: mounted_screen,
            log,
            result,
            tools,
        } = self.mounted_views(under_visible, over, placement_scene.as_ref());
        furniture.tools = tools;
        let view = self.show.latest().map(|update| &update.view);
        let input = ScreenIn {
            placement_scene: placement_scene.as_ref(),
            ..self.screen_in()
        };
        game_hud::hud::badges::register(&input.hud());
        let speed_spots = game_hud::hud::badges::spots(&input.hud());
        let mut full = game_hud::prompts::faces(&input.hud());
        full.extend(game_hud::hud::furniture_faces(&input.hud()));
        // On the desktop the hand and the stack show cards' full frames, as the web interface
        // does; on the phone the battlefield frame.
        let read_whole = view
            .filter(|_| input.profile.data().table_style.full_card_faces)
            .map(|view| self.show.faces().list().read_whole(view));
        // Analytics shades the table before the opening screen appears. The bug report keeps
        // the screen it captured. Before the first view and prompt, the game screen leaves the
        // table clear. The first view supplies the players' furniture, and the final view
        // supplies the result.
        let under = if over.is_some() {
            over_view
        } else if !under_visible
            || (self.features.screen == Screen::Game
                && input.prompt.is_none()
                && input.view.is_none())
        {
            None
        } else {
            mounted_screen.or_else(|| self.compose_screen(&input, furniture, log, result))
        };
        let game_opening =
            self.features.screen == Screen::Game && game_hud::screens::opening::shown(&input.hud());
        // The bug report captures the opening under its sheet. Keep the same life HUD and
        // opening-hand placement while the header is still drawn.
        let opening = under.is_some() && game_opening;
        let mulligan = Mulligan::of(&input.hud(), opening);
        let shown = match sheet {
            Some(_) if card => sheet_view,
            // Settings over a game dims the table as the game menu that opened it does.
            Some(Sheet::Settings) if self.features.screen == Screen::Game => {
                sheet_view.map(|card| card.background(kit_base::tokens::color::BACKDROP))
            }
            Some(Sheet::Settings | Sheet::GameMenu) => sheet_view,
            Some(_) => Some(bug_report::compose(under, sheet_view)),
            None => self.over_shortcut(under, &input),
        };
        let shown = self.compose_console(shown);
        self.features.opening.show(opening, mulligan);
        // While the opening shows the hand, the table's hand waits below the window, as the web's
        // desktop board holds it away under the opening, a sheet open over it or not; the
        // phone's board does not.
        if self.show.table().layout().style.hand_away > 0.0
            && self.show.hold_hand_away(game_opening, self.layout_window())
        {
            self.prepare_resized();
        }
        if let Some(probe) = &mut self.probe {
            probe.attempts = placement_scene
                .as_ref()
                .map_or_else(Vec::new, PlacementScene::take_attempts);
        }
        self.frame.clearances = placement_scene.map_or_default(PlacementScene::into_clearances);
        self.mount_screen(shown, exchange);
        self.show.set_speed_spots(speed_spots);
        self.features.opening.coin_element = (opening || self.bug_open())
            .then(|| {
                self.layer
                    .screen_element(game_hud::screens::opening::coin::NAME)
            })
            .flatten();
        self.restore_menu_position(menu_position);
        self.focus_waiting();
        self.layer.scroll_to_end(game_hud::hud::log::LIST);
        self.place_shown();
        let read_whole = read_whole
            .iter()
            .flat_map(|faces| faces.faces().iter().copied());
        self.show
            .faces_mut()
            .show_full(full.into_iter().chain(read_whole));
        self.show_gear();
        self.refresh_music();
    }

    /// Whether changing what the client shows from `previous` to `shown` exchanges the menu
    /// panel's contents, and if so whether it returns to a parent (`Layer::exchange_menu`). Over
    /// the menu, Settings is a menu card in the same panel as the pages, so opening and closing it
    /// exchanges the panel's contents as a page change does. Closing it returns.
    fn menu_exchange(&self, previous: Shown, shown: Shown) -> Option<bool> {
        let card = |sheet: Option<Sheet>| matches!(sheet, None | Some(Sheet::Settings));
        (shown != previous
            && shown.2.is_some()
            && previous.2.is_some()
            && card(shown.1)
            && card(previous.1))
        .then(|| match (previous.1, shown.1) {
            (Some(_), None) => true,
            (None, Some(_)) => false,
            _ => self
                .features
                .menu
                .as_ref()
                .is_some_and(|menu| menu.returning),
        })
    }

    /// Mounts `shown`, exchanging the menu panel's contents when `exchange` gives the direction
    /// of a menu change: `Some(true)` when it returns to a parent.
    fn mount_screen(&mut self, mut shown: Option<Element>, exchange: Option<bool>) {
        if let Some(screen) = &mut shown {
            self.append_notice(screen);
        }
        let duration = self.data().flat.transition_ms;
        let transitions = if self.probe.is_some() {
            kit_ui::widgets::screen::with_recorded_transitions
        } else {
            kit_ui::widgets::screen::with_transitions
        };
        match (shown, exchange) {
            (Some(screen), Some(returning)) => self.layer.exchange_menu(screen, returning),
            (shown, _) => self
                .layer
                .show(shown.map(|screen| transitions(screen, duration))),
        }
    }

    /// Asks the host for the music the screen calls for, if it has changed. The result music
    /// starts with the result screen, which waits for the game-ending script to play out
    /// (`result::write`), so until then the game's music goes on, though the latest view already
    /// says the game is over. The frame calls this too, since the show settling rebuilds nothing.
    pub(super) fn refresh_music(&mut self) {
        let shown = self.show.shown().map(|update| &update.view);
        let latest = self.show.latest().map(|update| &update.view);
        let view = if self.show.settled() {
            shown.or(latest)
        } else {
            shown.filter(|shown| !matches!(shown.status, Status::Over { .. }))
        };
        let music = screens::music(self.features.screen, view);
        if music != self.features.music {
            self.features.music = music;
            self.requests.push_back(Request::Music(music));
        }
    }

    /// Updates the opening clock and whether a result can be dismissed.
    fn refresh_screen_state(&mut self) {
        let played = self.show.shown();
        self.features.opening.update(
            played.filter(|_| {
                self.features.screen == Screen::Game
                    && self.features.sheet != Some(Sheet::Analytics)
            }),
            self.features.bug().table_time(self.now),
            self.show.table().data().shown.opening.flip_ms,
        );
        // A result put aside comes back with the next game's end. A viewer who has left a game
        // that goes on keeps their choice to watch it until a game they are still in.
        if self.show.latest().is_none_or(|update| {
            !matches!(update.view.status, Status::Over { .. } | Status::Stopped)
                && update.view.players.you().left.is_none()
        }) {
            self.features.reset_result();
        }
    }

    /// Fills the HUD positions in the game screen from the registered views.
    fn game_furniture(&mut self, visible: bool) -> Furniture {
        if !visible || self.features.screen != Screen::Game || self.features.throw_open() {
            return Furniture::default();
        }
        let input = self.screen_in().hud();
        let steps = game_hud::hud::steps::Inputs::shown(&input, self.features.steps().open);
        let dock = game_hud::hud::full_control::Inputs::dock(&input);
        let band = game_hud::hud::full_control::Inputs::middle_band(&input);
        let players = input
            .profile
            .data()
            .hud
            .table
            .contains(&kit_base::data::profiles::Piece::Players)
            .then(|| game_hud::hud::players::players(&input))
            .flatten();
        let viewer = game_hud::hud::viewer::Inputs::new(
            self.show.table().profile(),
            self.window.size,
            self.show.latest().map(|update| &update.view),
            self.views,
            &self.words,
        )
        .map(|inputs| game_hud::hud::viewer::Inputs {
            picking: input
                .prompt
                .is_some_and(game_hud::prompts::picks_in_graveyard),
            ..inputs
        });
        Furniture {
            players,
            companions: game_hud::hud::companion::furniture(&input),
            exile: game_hud::hud::exile::furniture(&input),
            badges: game_hud::hud::badges::furniture(&input),
            companion_dialog: game_hud::hud::companion::dialog(
                &input,
                self.features.companion_inspected,
            ),
            steps: self.features.step_view(steps),
            dock_full_control: dock.map(|input| self.features.full_control_view(input)),
            band_full_control: band.map(|input| self.features.full_control_view(input)),
            viewer: self
                .seen_cards_view()
                .or_else(|| viewer.and_then(|input| self.features.viewer_view(input))),
            prompt: None,
            tools: None,
        }
    }

    /// Adds the mounted prompt to the game screen's furniture and overlays.
    fn compose_screen(
        &self,
        input: &ScreenIn<'_>,
        mut furniture: Furniture,
        log: Option<Element>,
        result: Option<Element>,
    ) -> Option<Element> {
        // The prompt takes presses only after the script of its view has played out.
        furniture.prompt = (input.screen == Screen::Game)
            .then(|| {
                self.features
                    .prompt_view(&input.hud(), self.probe.is_some())
            })
            .flatten()
            .map(|mut prompt| {
                // The slider under a tray fan that scrolls is drawn apart from the prompt's view,
                // which is kept from frame to frame, so that scrolling builds only the slider anew.
                let slider = self
                    .show
                    .table()
                    .tray_scroll(0)
                    .and_then(|scroll| game_hud::prompts::slider::slider(&input.hud(), scroll));
                prompt.children.extend(slider);
                prompt
            })
            .map(Element::waits);
        screens::screen(input, furniture, log, result)
    }

    /// Builds registered views while their inputs are borrowed from the client.
    fn mounted_views(
        &mut self,
        under_visible: bool,
        over: Option<Sheet>,
        placement_scene: Option<&PlacementScene>,
    ) -> MountedViews {
        // A private look opens the elements that wait for the table, and the rest of its script is
        // still to play. The result would cover the look's Done button.
        let looking = self.seen_cards_mounted();
        self.with_mounted_inputs(placement_scene, |features, feature_inputs| {
            let sheet = feature_inputs.hud.sheet;
            let sheet_view =
                sheet.and_then(|sheet| features.view(Placement::Sheet(sheet), feature_inputs));
            let over = over.and_then(|over| features.view(Placement::Sheet(over), feature_inputs));
            let log = (under_visible && feature_inputs.screen == Screen::Game)
                .then(|| features.view(Placement::GameLog, feature_inputs))
                .flatten();
            let mounted_screen = under_visible
                .then(|| features.view(Placement::Screen(feature_inputs.screen), feature_inputs))
                .flatten();
            let result = (under_visible && feature_inputs.screen == Screen::Game && !looking)
                .then(|| features.view(Placement::GameOver, feature_inputs))
                .flatten();
            let tools = (under_visible && feature_inputs.screen == Screen::Game)
                .then(|| features.view(Placement::TableTools, feature_inputs))
                .flatten();
            MountedViews {
                sheet: sheet_view,
                over,
                screen: mounted_screen,
                log,
                result,
                tools,
            }
        })
    }

    /// Builds a registered feature's view using the same state and inputs as its screen.
    pub(crate) fn feature_element(&mut self, id: &str) -> Option<Element> {
        let placement = self.placement_scene();
        self.with_mounted_inputs(placement.as_ref(), |features, inputs| {
            features.view_named(id, inputs)
        })
    }
}
