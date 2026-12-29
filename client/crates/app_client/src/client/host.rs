//! What a host reads from the client core between frames: the queues it drains after each
//! frame (requests, commands, wanted glyphs and faces, sounds), when to draw the next frame, the
//! surface it last laid out, and the hooks that tests and tools use to read the table and record
//! scripts (docs/vellum-3d.md, "Hosts").

use std::sync::Arc;

use game_hud::prompts;
use game_play::play::record::{Plant, ScriptRecord};
use game_table::table::Table;
use kit_base::data::Data;
use kit_frame::frame::{Frame, Sound, Wake};
use kit_ui::input::{FaceId, GlyphKey, Tier};
use kit_ui::layout::Layer;
use vellum_protocol::script::Verb;

use app_screens::screens::Screen;

use super::{Client, Request, SessionCommand};

impl Client {
    /// The tuning data supplied by the host.
    pub fn data(&self) -> &Arc<Data> {
        self.show.table().data()
    }

    /// The visual tier frames are drawn in. It starts at Baseline (docs/vellum-3d.md, "Choosing a
    /// tier"), follows `Input::Tier`, and stays Baseline for the rest of the session once memory
    /// has run low.
    #[must_use]
    pub fn tier(&self) -> Tier {
        self.tier
    }

    /// The active language: the player's saved choice, or the host's system language if it is
    /// one of the six, else English.
    #[must_use]
    pub fn locale(&self) -> crate::settings::Locale {
        self.settings
            .locale
            .or(self.features.system_locale)
            .unwrap_or_default()
    }

    /// Whether the frame is showing the start screen.
    #[must_use]
    pub fn start_screen_shown(&self) -> bool {
        self.features.screen == Screen::Start
    }

    /// Whether each frame records how its flat-layer elements look and the words of each line
    /// of text (`Frame::looking`), for the frame inspector.
    pub fn set_looking(&mut self, looking: bool) {
        self.wake = Wake::Now;
        self.frame.looking = looking;
    }

    /// Moves the clock on to `now`, in nanoseconds since the client started, for an input that
    /// arrives between frames at that time. An input otherwise takes the time of the last frame
    /// (`handle`), and a host that draws no frames while nothing moves can hand over a touch
    /// seconds after it: a tap that woke the app would seem held that long, and so would not
    /// count toward a double tap.
    pub fn catch_up(&mut self, now: u64) {
        self.now = self.now.max(now);
    }

    /// The spans and streaks the table shows.
    #[must_use]
    pub fn lit(&self) -> &game_play::light::Lit {
        self.show.lit()
    }

    /// The spans and streaks the table shows, for the marks and arrows a prompt begins and ends
    /// itself, timed by the session's `own_timings`.
    pub fn lit_mut(&mut self) -> &mut game_play::light::Lit {
        self.wake = Wake::Now;
        self.show.lit_mut()
    }

    /// From now on, keeps a record of every script the client is given, for the interface
    /// checks (`Show::record`).
    pub fn record(&mut self) {
        self.show.record();
        self.features.prompts.record();
    }

    /// Every step the prompts have made themselves since `record` was called, in order.
    #[must_use]
    pub(crate) fn own_history(&self) -> &[prompts::OwnRecord] {
        self.features.prompts.history()
    }

    /// The record of every script given since `record` was called, in order.
    #[must_use]
    pub fn history(&self) -> &[ScriptRecord] {
        self.show.history()
    }

    /// Plants a fault in a script not given yet, to test the interface checks.
    pub fn plant(&mut self, plant: Plant) {
        self.show.plant(plant);
    }

    /// When the first notice shown or to be shown ends, as of the last `frame`, if there is one
    /// (`Show::notice_end`).
    #[must_use]
    pub(crate) fn notice_end(&self) -> Option<u64> {
        self.show
            .notice_end()
            .map(|end| self.features.bug().frame_time(end))
    }

    /// The frame the last `frame` made, without making another: what the host read back, for
    /// the element tree a bug report keeps beside its picture.
    #[must_use]
    pub fn last_frame(&self) -> &Frame {
        &self.frame
    }

    /// Whether a click on a prompt has been sent and the session has not yet replied, during
    /// which the prompt's controls wait for the reply.
    #[must_use]
    pub fn waiting_for_reply(&self) -> bool {
        self.features.prompts.waiting_for_reply()
    }

    /// Whether every script given to the table has played out, as of the last `frame`.
    #[must_use]
    pub fn settled(&self) -> bool {
        self.show.settled()
    }

    /// The pointer on the table, for tests that read the held card's lean.
    #[must_use]
    pub fn pointer(&self) -> &game_play::pointer::Pointer {
        self.show.pointer()
    }

    /// The flat layer, for tests that show an element of their own in place of the screen. The
    /// next change of screen, sheet or settings shows the screen again.
    pub fn layer_mut(&mut self) -> &mut Layer {
        self.wake = Wake::Now;
        &mut self.layer
    }

    /// The table, for tests and tools that read the camera.
    #[must_use]
    pub fn table(&self) -> &Table {
        self.show.table()
    }

    /// When the next frame is needed: as of the last call to `frame`, or `Now` once an input
    /// has arrived since, because any input ends the wait.
    #[must_use]
    pub fn wake(&self) -> Wake {
        if self.story_moving() {
            Wake::Now
        } else {
            self.wake.or_at(self.features.next_frame())
        }
    }

    /// A time until which `wake` says `Now` at every instant from the last call to `frame`, when
    /// no input arrives (`Show::busy_until`). It is that frame's time while the bug report or the
    /// debug console is open, because either can stop the table's clock.
    #[must_use]
    pub fn busy_until(&self) -> u64 {
        if self.console_open() || self.bug_open() {
            self.now
        } else {
            self.show.busy_until(self.now)
        }
    }

    /// When to paint a live frame, including visual effects that never delay play.
    #[must_use]
    pub fn display_wake(&self) -> Wake {
        if self.console_open() {
            return self.wake();
        }
        if self.features.opening.coin_moving
            || (!self.bug_open() && self.features.result_intro.due().is_some())
            || self.features.banner_state().thinking()
            || self.features.banner_state().day_night_moving()
            || self.features.update_notice.turning()
            || self.dealing_spinner_turning()
            || self.frame.ambient_motion
        {
            Wake::Now
        } else {
            let banner = if self.bug_open() {
                None
            } else {
                self.features
                    .banner_state()
                    .hide_at(self.show.table().data().hud)
                    .map(|at| self.features.bug().frame_time(at))
            };
            self.wake().or_at(banner).or_at(self.bug_hint_due())
        }
    }

    /// The next verb that a script played as an instant change because it is not built yet,
    /// each verb returned once, for the host to log.
    pub fn next_unbuilt(&mut self) -> Option<Verb> {
        self.show.next_unbuilt()
    }

    /// How many script steps the table played over could not take so far; each made the step
    /// after it place the whole table instead of moving its cards.
    #[must_use]
    pub fn unplaced(&self) -> usize {
        self.show.unplaced()
    }

    /// The verbs of the script playing as of the last `frame`, for the host's log of late
    /// frames.
    pub fn playing_verbs(&self) -> impl Iterator<Item = Verb> + '_ {
        let verbs = self.show.playing_verbs();
        Verb::ALL
            .iter()
            .enumerate()
            .filter(move |(index, _)| verbs & (1 << index) != 0)
            .map(|(_, verb)| *verb)
    }

    /// The sounds that begin in the last frame made (`Frame::sounds`), for the host to play.
    #[must_use]
    pub fn sounds(&self) -> &[Sound] {
        &self.frame.sounds
    }

    /// The next thing the client asks of the platform, if any.
    pub fn next_request(&mut self) -> Option<Request> {
        self.requests.pop_front()
    }

    /// The next command for the session, if any. The host sends it to the session thread and
    /// passes the answer back as `Input::Reply`.
    pub fn next_command(&mut self) -> Option<SessionCommand> {
        self.commands.pop_front()
    }

    /// The surface the client last laid out, in logical points.
    #[must_use]
    pub fn surface_size(&self) -> kit_ui::input::Size {
        self.window.size
    }

    /// Physical pixels per logical point, used to prepare icons and prewarm text for the surface.
    #[must_use]
    pub fn surface_scale(&self) -> f32 {
        self.window.scale
    }

    /// The glyphs that laid-out text needs and no atlas page holds yet. Each is returned once.
    /// The host hands them to the rasterizer.
    pub fn wanted_glyphs(&mut self) -> impl Iterator<Item = GlyphKey> + '_ {
        let story = self.stories.wanted_glyphs();
        self.layer.glyphs_mut().drain_wanted().chain(story)
    }

    /// The faces a card being read needs at full size and has not been asked for yet (a card in
    /// the inspector). Each is returned once. The host hands them to its asset workers, which
    /// report each one's full-size layer as an `AssetReady::Face`.
    pub fn wanted_faces(&mut self) -> impl Iterator<Item = FaceId> + '_ {
        let story = self.active_story_faces();
        let preview = story.then(|| {
            self.stories
                .board_mut()
                .expect("active story board")
                .wanted_faces()
        });
        let main = (!story).then(|| self.show.faces_mut().drain_wanted());
        main.into_iter()
            .flatten()
            .chain(preview.into_iter().flatten())
    }

    /// The faces of the cards in the hands, on the stack and on the battlefield of the latest
    /// view (`FaceList::in_view`), whose scans the host downloads before the others'. None
    /// while a story's board is shown.
    pub fn faces_in_view(&self) -> impl Iterator<Item = FaceId> + '_ {
        let view = (!self.active_story_faces())
            .then(|| self.show.latest())
            .flatten()
            .map(|update| &update.view);
        let list = self.show.faces().list();
        view.into_iter().flat_map(move |view| list.in_view(view))
    }

    /// The faces the table shows at full size now (`Faces::shown_full`), whose full-size layers
    /// the host's asset workers reuse last. None while a story's board is shown.
    #[must_use]
    pub fn shown_full_faces(&self) -> &[FaceId] {
        if self.active_story_faces() {
            &[]
        } else {
            self.show.faces().shown_full()
        }
    }
}
