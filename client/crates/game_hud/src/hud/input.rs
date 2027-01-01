//! Inputs to the furniture and overlays shown over a game.

use vellum_protocol::prompt::PromptView;
use vellum_protocol::protocol::Side;
use vellum_protocol::script::{Subject, Turn};
use vellum_protocol::{PlayerView, StopsSetting};

use super::placement_scene::PlacementScene;
use crate::inspect::Viewed;
use crate::inspect::revealed::RevealedFace;
use crate::navigation::Sheet;
use game_table::faces::FaceList;
use game_table::profiles::Profile;
use game_table::table::{Pager, PerSide, Window};
use game_table::words::Words;
use kit_base::geometry::Rect;
use kit_ui::widgets::Fields;

/// The game view, playback state and UI state that the HUD reads.
#[derive(Clone, Copy, Debug)]
#[allow(clippy::struct_excessive_bools)]
pub struct HudIn<'a> {
    pub data: &'a kit_base::data::Data,
    pub window: Window,
    pub profile: Profile<'a>,
    pub view: Option<&'a PlayerView>,
    pub played: Option<&'a PlayerView>,
    pub turn: Option<Turn>,
    /// The badged designations, such as the monarch, that each player holds as the table shows
    /// them, one bit for each, for each side the table has a region for (`badges::held`).
    pub badges: PerSide<u8>,
    /// Each player's speed as the table shows it, 0 for none (`badges::speeds`).
    pub speeds: PerSide<u8>,
    /// The buttons to an exile pile that stand aside for a card flying into it (`exile::aside`).
    pub exiles_aside: [bool; super::exile::SLOTS],
    /// The phone pager of a game of more than two players: the opponent whose board the table
    /// shows and where each opponent's badge stands, which take the place of their orbs.
    pub pager: Option<&'a Pager>,
    /// The player the focused button names, whose orb or pager badge is highlighted.
    pub named: Option<Side>,
    /// Battlefield rows whose members share a single hit target.
    pub rows: &'a game_table::table::Rows,
    pub prompt: Option<&'a PromptView>,
    /// The choices in the Propose Shortcut modal, while it is open over the priority.
    pub proposing: Option<&'a crate::prompts::router::Proposing>,
    /// The iteration in the responder modal's stepper, once the viewer has stepped it.
    pub responding: Option<crate::prompts::router::Responding>,
    pub browser_hidden: bool,
    /// The stops and full control preferences used to draw the game controls.
    pub stops: StopsSetting,
    /// Whether the player holds the key or button that gives full control while it is down.
    /// Full control's indicator shows while it is held, before the session's view says so.
    pub full_control_held: bool,
    pub sheet: Option<Sheet>,
    pub faces: Option<&'a FaceList>,
    pub viewing: Option<Viewed>,
    pub revealed: &'a [RevealedFace],
    pub carried: Option<Subject>,
    pub spinning: bool,
    pub placement_scene: Option<&'a PlacementScene>,
    /// Bounds of the open desktop game log panel when it has entries, so prompts keep clear of it.
    pub log_panel: Option<Rect>,
    /// Bounds of the open card inspector float, so centered table prompts keep clear of it.
    pub inspector_panel: Option<Rect>,
    /// The right edge of the permanents in the viewer's back row on the desktop, in window points,
    /// so that the dock's question can be written right of them.
    pub back_row_right: Option<f32>,
    /// The right edge of the viewer's player counter badges (such as energy or radiation) beside
    /// their step stops, in window points, so the desktop dock keeps clear of them.
    pub your_counters_right: Option<f32>,
    pub fields: &'a Fields,
    /// Interface font-scale multiplier (`1.0` at 100%).
    pub font_scale: f32,
    /// Whether the game log panel is open.
    pub log_open: bool,
    /// Turns the messages in the view into text.
    pub words: &'a Words,
    /// The room of a game played with other people's apps, which says whom the game waits for.
    pub room: &'a super::waiting::Room,
}

impl HudIn<'_> {
    /// Each side the table has a region for, the viewer first, as `badges` lists them.
    pub fn sides(&self) -> impl Iterator<Item = vellum_protocol::protocol::Side> + use<> {
        self.badges.sides()
    }
}
