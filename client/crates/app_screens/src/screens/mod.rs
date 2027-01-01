//! Screens: what the flat layer shows on each of the web interface's routes, and the sheets
//! that open over them (docs/vellum-3d.md, "The flat layer"). `screen` is one match that calls
//! one function per file, so each screen is built in its own file.

pub mod amethyst;
pub mod analytics;
pub mod bug_report;
pub mod gallery;
pub mod game_menu;
pub mod settings;
pub mod start;
pub mod testing;
pub mod tools;

pub use game_hud::hud::steps::steps as game_steps;
pub use game_hud::navigation::{Screen, Sheet};
use game_hud::screens::game;
pub use game_play::sound::Music;
pub use settings::{GEAR_INSET, corner};

use game_hud::inspect::Viewed;
use vellum_protocol::prompt::PromptView;
use vellum_protocol::protocol::{OutcomeView, Side, Status};
use vellum_protocol::script::{Subject, Turn};
use vellum_protocol::{PlayerView, StopsSetting};

use game_hud::hud::HudIn;
use game_hud::hud::placement_scene::PlacementScene;
use game_hud::inspect::revealed::RevealedFace;
use game_table::faces::FaceList;
use game_table::table::Window;
use game_table::words::Words;
use kit_base::geometry::Rect;
use kit_ui::element::{Action, Element};
use kit_ui::widgets::Fields;

/// The level from 0 to 100 shown by the slider whose press is `action`: a sound level on the
/// settings sheet, the AI's effort on the start screen, or the Amethyst gallery sample slider.
/// `None` for any other press.
#[must_use]
pub fn slider_level(action: &Action) -> Option<u8> {
    if let Some(setting) = settings::slider_setting(action) {
        return setting.level();
    }
    start::effort_level(action).or_else(|| amethyst::slider_level(action))
}

/// The press that moves the slider whose press is `action` to `level`, or `None` if `action`
/// is no slider's press.
#[must_use]
pub fn slider_to(action: &Action, level: u8) -> Option<Action> {
    if let Some(setting) = settings::slider_setting(action) {
        let to = setting.level().map(|_| setting.at_level(level))?;
        return Some(Action::new(settings::Message::Change(to)));
    }
    if start::effort_level(action).is_some() {
        return Some(Action::new(start::Message::Effort(level)));
    }
    amethyst::slider_to(action, level)
}

/// Everything a screen function reads.
#[derive(Clone, Copy, Debug)]
#[allow(clippy::struct_excessive_bools)] // Each is one independent screen flag.
pub struct ScreenIn<'a> {
    pub data: &'a kit_base::data::Data,
    /// The screen the client is on, which a sheet opens over.
    pub screen: Screen,
    pub window: Window,
    pub profile: game_table::profiles::Profile<'a>,
    /// The latest view of the game, if one has started.
    pub view: Option<&'a PlayerView>,
    /// The latest view whose script has played out, which the table shows at rest. The web
    /// interface draws the screen around its table from this view (`Playback.update` in
    /// `ui/src/stage/playback.ts`), so a screen that must keep in step with the table, as the
    /// opening does while the hands are dealt and mulliganed, reads it rather than `view`.
    pub played: Option<&'a PlayerView>,
    /// The turn and step the table shows now, as the scripts played so far set them
    /// (`Show::turn_at`), which the step row lights; `None` until the table has shown a view.
    pub turn: Option<Turn>,
    /// The badged designations each player holds as the table shows them now
    /// (`game_hud::hud::badges::held`).
    pub badges: game_table::table::PerSide<u8>,
    /// Each player's speed as the table shows it (`game_hud::hud::badges::speeds`).
    pub speeds: game_table::table::PerSide<u8>,
    /// The buttons to an exile pile that stand aside (`game_hud::hud::exile::aside`).
    pub exiles_aside: [bool; game_hud::hud::exile::SLOTS],
    /// The phone pager of a game of more than two players, if the table shows one.
    pub pager: Option<&'a game_table::table::Pager>,
    /// The player the focused button names (`HudIn::named`).
    pub named: Option<vellum_protocol::protocol::Side>,
    /// Battlefield rows whose members share a single hit target.
    pub rows: &'a game_table::table::Rows,
    /// The open prompt, if any.
    pub prompt: Option<&'a PromptView>,
    /// The choices in the Propose Shortcut modal, while it is open over the priority.
    pub proposing: Option<&'a game_hud::prompts::router::Proposing>,
    pub responding: Option<game_hud::prompts::router::Responding>,
    /// The player has put the current prompt's card browser aside.
    pub browser_hidden: bool,
    /// Whether full control is enabled.
    pub full_control: bool,
    /// Whether the player holds the key or button that gives full control while it is down
    /// (`HudIn::full_control_held`).
    pub full_control_held: bool,
    /// Where the player stops with the stack empty.
    pub stops: StopsSetting,
    /// The sheet open over the screen, if any.
    pub sheet: Option<Sheet>,
    /// What each text field holds, by its name.
    pub fields: &'a Fields,
    /// Turns the messages in the view into text.
    pub words: &'a Words,
    /// The card the pointer is over that the inspector shows, if any (`inspect::inspector`).
    /// The faces of the match.
    pub faces: Option<&'a FaceList>,
    /// The pile whose viewer is open, if any (`inspect::viewer`).
    pub viewing: Option<Viewed>,
    /// The faces of the Revealed Cards pile, the first revealed first, which its viewer lists.
    pub revealed: &'a [RevealedFace],
    /// The item of an order prompt's row that the pointer carries along it, which a float draws
    /// in its place (`Client::carry_item`).
    pub carried: Option<Subject>,
    /// Whether the opening still shows the coin flip it began with, holding back who starts and
    /// the open decision (`opening::opening`).
    pub spinning: bool,
    /// The scene used to place controls in the phone layout.
    pub placement_scene: Option<&'a PlacementScene>,
    /// Bounds of the open desktop game log panel when it has entries, so prompts keep clear of it.
    pub log_panel: Option<Rect>,
    /// Bounds of the open card inspector float, so centered table prompts keep clear of it.
    pub inspector_panel: Option<Rect>,
    /// The right edge of the permanents in the viewer's back row on the desktop, in window points,
    /// so that the dock's question can be written right of them.
    pub back_row_right: Option<f32>,
    /// The right edge of the viewer's player counter badges beside their step stops, in window
    /// points, so the desktop dock keeps clear of them.
    pub your_counters_right: Option<f32>,
    /// Interface font-scale multiplier (`1.0` at 100%).
    pub font_scale: f32,
    /// Whether the game log panel is open.
    pub log_open: bool,
    /// The room of a game played with other people's apps, which says whom the game waits for.
    pub room: &'a game_hud::hud::waiting::Room,
}

impl<'a> ScreenIn<'a> {
    /// What the game furniture and inspector read from this screen.
    #[must_use]
    pub fn hud(&self) -> HudIn<'a> {
        HudIn {
            data: self.data,
            window: self.window,
            profile: self.profile,
            view: self.view,
            played: self.played,
            turn: self.turn,
            badges: self.badges,
            speeds: self.speeds,
            exiles_aside: self.exiles_aside,
            pager: self.pager,
            named: self.named,
            rows: self.rows,
            prompt: self.prompt,
            proposing: self.proposing,
            responding: self.responding,
            browser_hidden: self.browser_hidden,
            stops: StopsSetting {
                full_control: self.full_control || self.full_control_held,
                ..self.stops
            },
            full_control_held: self.full_control_held,
            sheet: self.sheet,
            faces: self.faces,
            viewing: self.viewing,
            revealed: self.revealed,
            carried: self.carried,
            spinning: self.spinning,
            placement_scene: self.placement_scene,
            log_panel: self.log_panel,
            inspector_panel: self.inspector_panel,
            back_row_right: self.back_row_right,
            your_counters_right: self.your_counters_right,
            fields: self.fields,
            font_scale: self.font_scale,
            log_open: self.log_open,
            room: self.room,
            words: self.words,
        }
    }
}

/// Composes the game route.
#[must_use]
pub fn screen(
    input: &ScreenIn,
    furniture: game::Furniture,
    log: Option<Element>,
    result: Option<Element>,
) -> Option<Element> {
    Some(match input.screen {
        Screen::Start | Screen::Testing | Screen::Gallery => {
            return None;
        }
        Screen::Game => game::game(
            &input.hud(),
            furniture,
            log,
            result,
            Action::new(game_menu::Message::Open),
        ),
    })
}

/// The music that plays on `screen` with `view` the latest view of the game, as the web
/// interface's `useMusic` call in `ui/src/App.tsx` chooses it: none in the gallery, the menu's
/// music off the game screen, the game's while it goes on, then a win or a loss once it is
/// over. A game with no view yet is going on.
#[must_use]
pub fn music(screen: Screen, view: Option<&PlayerView>) -> Option<Music> {
    Some(match screen {
        Screen::Gallery => return None,
        Screen::Start | Screen::Testing => Music::Menu,
        Screen::Game => match view.map(|view| &view.status) {
            Some(Status::Over {
                outcome:
                    OutcomeView::Win {
                        winner: Side::YOU, ..
                    },
            }) => Music::Win,
            Some(Status::Over { .. }) => Music::Loss,
            _ => Music::Game,
        },
    })
}
