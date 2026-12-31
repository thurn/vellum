//! Checking a whole recording (docs/vellum-3d.md, "Interface checks" and "Test speed"): every
//! interface check, at the check times or on every tick.
//!
//! A recording is played twice. The first time the client keeps a record of every script, which
//! gives the check times and the segments and steps that the segment checks read. The second
//! time the frame checks run on the frame at each check time, and the subject of each step is
//! sampled for "every step shown". Both plays are the same, because a recording plays on its own
//! clock, whenever its frames are drawn. A listed test (`Page::check_all_owned`) therefore draws
//! only the frames that something reads or that can start a motion.

mod beside_pass;
mod visibility;

use std::collections::BTreeSet;

use super::{Capture, DriverError, Page, StepMoment};
use game_play::play::record::{Plant, Planted, ScriptRecord};
use game_probe::agent::steps::{self, Found, Sample, Visibility, card_of, step_nanoseconds};
use game_probe::agent::{check_with, schedule};
use game_table::table::Camera;
use kit_base::data::Audit;
use kit_frame::frame::Frame;
use kit_probe::agent::checks::{KeptArrow, check_and_keep_arrows};
use kit_probe::agent::navigable;
use kit_probe::agent::tree::locator_of;
use kit_probe::agent::{self, Checked, Context, Fault, Rule, Subject};
use kit_scene::hit::bounds;
use kit_ui::input::Rect;
use vellum_protocol::script::Verb;
use visibility::{check_shown_steps, judged};

/// The rules whose faults [`Page::check_over_time`] finds as [`Page::check_all`] does. The
/// segment checks find `Jump`, `RestPlacement`, `StepTime` and `Crowded` from the record of the
/// scripts, the life orb's anchor finds `Jump` and the face checks and "every step shown" find
/// `StepShown`.
pub const OVER_TIME: [Rule; 5] = [
    Rule::Jump,
    Rule::RestPlacement,
    Rule::StepTime,
    Rule::StepShown,
    Rule::Crowded,
];

/// Which checks a pass over a recording runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Scope {
    /// Every interface check.
    Every,
    /// Only the checks that find the rules of [`OVER_TIME`].
    OverTime,
}

/// Which of the frames that only sample "every step shown" a pass draws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Sampling {
    /// Every one the schedule holds.
    Every,
    /// Those that can still change whether a step passes (`steps::settled`). The pass gives no
    /// result when a step fails on them, since the fault's words count every frame.
    UntilSettled,
}

/// Which frames `check_all` evaluates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The frames at the check times: where a fault can begin.
    AtCheckTimes,
    /// The frame at every tick of the clock, the exhaustive form the sweep runs.
    EveryTick,
}

/// One step of one script that "every step shown" judges, with what the frames showed of it.
struct Judged {
    script: usize,
    step: usize,
    verb: Verb,
    /// When it plays, in real time, and until (not including) when its subject is sampled.
    from: u64,
    to: u64,
    until: u64,
    samples: Vec<Sample>,
    /// Its subject as the first frame that drew it named it.
    subject: Option<Subject>,
    /// Whether any frame was evaluated while it played.
    evaluated: bool,
    /// Whether every frame evaluated while it played drew the opening's screen
    /// (`Visibility::opening_up`), which shows what the step does in its place.
    under_opening: bool,
}

/// The focus targets of the last checked frame, and what the checks of them found, for the next
/// frame to reuse while the listing is the same.
struct Targets {
    list: Vec<kit_scene::targets::Target>,
    listing: kit_scene::targets::Listing,
    scratch: kit_scene::hit::Scratch,
    /// The first focus, how many targets "navigable" judged and whether it found a fault.
    navigated: Option<(Option<usize>, usize, bool)>,
    /// The target size "reachable" ran with and whether it found a fault.
    reached: Option<(f32, bool)>,
}

impl Targets {
    fn new() -> Self {
        Self {
            list: Vec::new(),
            listing: kit_scene::targets::Listing::with_cache(),
            scratch: kit_scene::hit::Scratch::default(),
            navigated: None,
            reached: None,
        }
    }
}

pub(super) struct CheckSchedule {
    checked: BTreeSet<u64>,
    found: Vec<Found>,
    face_checks: Vec<game_probe::agent::face_check::FaceCheck>,
    judged: Vec<Judged>,
    naming: BTreeSet<u64>,
    sampled: BTreeSet<u64>,
    pub(super) all: BTreeSet<u64>,
}

impl CheckSchedule {
    /// Counts frames in the schedule that are needed only to sample visibility.
    /// `sampled` already contains only on-clock ticks (and `end` when a window spans it)
    /// inside a judged step's half-open visibility window.
    fn visibility_only_frames(&self) -> usize {
        self.sampled
            .iter()
            .filter(|time| !self.checked.contains(time) && !self.naming.contains(time))
            .count()
    }
}

impl Page {
    /// The interface-check context for the page's present window and clock.
    #[must_use]
    pub fn context(&self) -> Context {
        let data = self.client.data();
        let profile = data.profiles.for_size(self.size);
        let safe_area = kit_base::geometry::Insets {
            bottom: self.safe_area.bottom.max(self.keyboard),
            ..self.safe_area
        };
        Context {
            size_class: profile.size_class,
            audit: data.audit,
            checks: profile.checks,
            size: self.size,
            safe_area,
            at: self.now,
        }
    }

    /// The check times as the recording plays with no action taken, in nanoseconds since
    /// its start. Includes each input, each segment's edges and `Segment::moments`, each
    /// step's edges, the first still frame after each script, and each flat layer transition's
    /// middle and end (`Client::own_times`). Times are ordered and unique.
    pub fn check_times(&mut self) -> Vec<u64> {
        let (played, end) = self.played();
        times(&played.given_at, &played.client, end)
    }

    /// Counts all scheduled frames and the subset needed only for visibility sampling.
    /// Playback determines the schedule before the audit draws those frames for its probes.
    #[must_use]
    pub fn scheduled_frame_counts(&self) -> (usize, usize) {
        let (played, end) = self.played();
        let schedule = self.check_schedule(&played, end, Mode::AtCheckTimes);
        (schedule.all.len(), schedule.visibility_only_frames())
    }

    pub(super) fn check_schedule(&self, played: &Page, end: u64, mode: Mode) -> CheckSchedule {
        let history = played.client.history();
        let audit = played.client.data().audit;
        let checked: Vec<u64> = match mode {
            Mode::AtCheckTimes => times(&played.given_at, &played.client, end),
            Mode::EveryTick => schedule::every_tick(self.tick.0, end),
        };
        let found = steps::segment_checks(history, audit);
        let judged = judged(history, played.client.table().camera(), audit);
        // The frames that name the objects of the faults the segment checks found.
        let naming: BTreeSet<u64> = found.iter().map(|found| found.at).collect();
        // "Every step shown" judges the share of frames in which a step's subject is seen, so
        // its subject is sampled at every tick while the step plays, in both modes: a sparser
        // sample would judge the same step differently.
        let sampled = schedule::sampled(
            judged.iter().map(|step| (step.from, step.until)),
            self.tick.0,
            end,
        );
        let all: BTreeSet<u64> = checked
            .iter()
            .copied()
            .chain(naming.iter().copied())
            .chain(sampled.iter().copied())
            .collect();
        CheckSchedule {
            checked: checked.into_iter().collect(),
            found,
            face_checks: game_probe::agent::face_check::collect(&self.views, history),
            judged,
            naming,
            sampled,
            all,
        }
    }

    /// Runs every interface check over the whole recording, as it plays with no action taken,
    /// on the frames `mode` names, and returns the faults and how many frames were evaluated.
    pub fn check_all(&mut self, mode: Mode) -> Checked {
        self.check_observing(mode, |_| {})
    }

    /// [`Self::check_all`] limited to the checks that judge how the recording plays over time,
    /// whose faults are the rules of [`OVER_TIME`]: the segment checks, "every step shown", the
    /// face checks and the life orb's anchor. The checks that judge each frame on its own
    /// (layout, overlap, text, navigation) are left out. Those were about four fifths of the
    /// differential test's CPU while it compared none of their faults.
    pub fn check_over_time(&mut self, mode: Mode) -> Checked {
        self.check_observing_with(mode, Scope::OverTime, |_| {})
    }

    /// Runs [`Self::check_over_time`] for both [`Mode::AtCheckTimes`] and [`Mode::EveryTick`]
    /// in a single playback pass, sharing both the initial schedule play-through and every
    /// frame that both schedules inspect.
    pub fn check_over_time_both(&mut self) -> (Checked, Checked) {
        let (played, end) = self.played();
        let sparse = self.check_schedule(&played, end, Mode::AtCheckTimes);
        let visibility_only_frames = sparse.visibility_only_frames();
        let every_checked: BTreeSet<u64> =
            schedule::every_tick(self.tick.0, end).into_iter().collect();
        let CheckSchedule {
            checked: sparse_checked,
            found,
            face_checks,
            mut judged,
            naming,
            sampled,
            all: sparse_all,
        } = sparse;
        let sparse_frames = sparse_all.len();
        let every_frames = every_checked
            .iter()
            .chain(&naming)
            .chain(&sampled)
            .copied()
            .collect::<BTreeSet<_>>()
            .len();
        let all: BTreeSet<u64> = sparse_all
            .into_iter()
            .chain(every_checked.iter().copied())
            .collect();
        let history = played.client.history();
        let audit = played.client.data().audit;
        let mut sparse_tally = script_counts(history);
        let mut every_tally = sparse_tally;
        let mut page = self.fresh(true);
        page.set_looking(true);
        let (mut sparse_faults, mut every_faults) = (Vec::new(), Vec::new());
        let mut sparse_anchors = game_probe::agent::LifeAnchors::default();
        let mut every_anchors = game_probe::agent::LifeAnchors::default();
        let mut named: Vec<Vec<Subject>> = vec![Vec::new(); found.len()];
        let mut window = visibility::Window::new(&judged);
        for &t in &all {
            page.advance_to(t);
            let mut context = page.context();
            context.at = t;
            let size = page.size;
            page.frame();
            let frame = page.client.last_frame();
            if sparse_checked.contains(&t) {
                game_probe::agent::face_check::check_frame(
                    &face_checks,
                    frame,
                    t,
                    &mut sparse_faults,
                );
                sparse_anchors.check(frame, &context, &mut sparse_tally, &mut sparse_faults);
            }
            if every_checked.contains(&t) {
                game_probe::agent::face_check::check_frame(
                    &face_checks,
                    frame,
                    t,
                    &mut every_faults,
                );
                every_anchors.check(frame, &context, &mut every_tally, &mut every_faults);
            }
            if sampled.contains(&t) {
                let visibility = Visibility::new(frame);
                window.sample(&mut judged, history, &visibility, t, size, audit);
            }
            if naming.contains(&t) {
                record_named(&mut named, &found, frame, t);
            }
        }
        let missing = page.missing_character_fault();
        let finish = |faults: Vec<Fault>, mut tally: agent::Judged, frames, vis| {
            let mut faults = unique(faults.into_iter().chain(missing.clone()));
            faults.extend(found.iter().zip(&named).map(|(f, e)| fault(f, e.clone())));
            check_shown_steps(&judged, history, audit, &mut tally, &mut faults);
            faults.sort_by_key(|f| f.at);
            Checked {
                faults,
                frames,
                visibility_only_frames: vis,
                line_pairs: 0,
                judged: tally,
            }
        };
        (
            finish(
                sparse_faults,
                sparse_tally,
                sparse_frames,
                visibility_only_frames,
            ),
            finish(every_faults, every_tally, every_frames, 0),
        )
    }

    /// Runs the same audit and lets an inspector observe each checked frame.
    pub fn check_observing(&mut self, mode: Mode, observe: impl FnMut(&Frame)) -> Checked {
        self.check_observing_with(mode, Scope::Every, observe)
    }

    fn check_observing_with(
        &mut self,
        mode: Mode,
        scope: Scope,
        observe: impl FnMut(&Frame),
    ) -> Checked {
        let (played, end) = self.played();
        self.fresh(true)
            .check_pass(&played, end, mode, scope, Sampling::Every, observe)
            .expect("a pass that samples every frame has a result")
    }

    /// [`Page::check_all`] for a page the caller has no further use for. A page that nothing has
    /// run on since `begin` (`Page::clean`) and that keeps a record of its scripts
    /// (`Opening::records`) equals `fresh(true)`, so it serves as the first play-through in
    /// place of one more copy. Any other page is checked as `check_all` does.
    ///
    /// It finds the same faults while drawing fewer frames. The play-through skips the ticks at
    /// which the client is certain to be moving ([`super::Stops::Rests`]), and the pass draws no
    /// frame for a step that is certain to pass ([`Sampling::UntilSettled`]). When a step then
    /// fails, the pass runs again with every sample, so the fault reads the same.
    pub fn check_all_owned(mut self, mode: Mode) -> Checked {
        if !(self.clean && self.capture == Capture::Scripts && self.now == 0) {
            return self.check_all(mode);
        }
        // A fresh copy starts with these empty (they stay unset on an opened page, where a seek
        // computes them), so give this page the same.
        self.moments = Some(Vec::new());
        self.steps = Some(Vec::new());
        let checked = self.fresh(true);
        self.stops = super::Stops::Rests;
        let end = self.play_to_end();
        let quick = Sampling::UntilSettled;
        if let Some(checked) = checked.check_pass(&self, end, mode, Scope::Every, quick, |_| {}) {
            return checked;
        }
        self.fresh(true)
            .check_pass(&self, end, mode, Scope::Every, Sampling::Every, |_| {})
            .expect("a pass that samples every frame has a result")
    }

    /// The checks over `self`, a page at its start, with `played` the recording played through
    /// to `end`. `None` only under [`Sampling::UntilSettled`], when a step may have a fault.
    fn check_pass(
        mut self,
        played: &Page,
        end: u64,
        mode: Mode,
        scope: Scope,
        sampling: Sampling,
        mut observe: impl FnMut(&Frame),
    ) -> Option<Checked> {
        let schedule = self.check_schedule(played, end, mode);
        let visibility_only_frames = match mode {
            Mode::AtCheckTimes => schedule.visibility_only_frames(),
            Mode::EveryTick => 0,
        };
        let CheckSchedule {
            checked,
            found,
            face_checks,
            mut judged,
            naming,
            sampled,
            all,
        } = schedule;
        let history = played.client.history();
        let audit = played.client.data().audit;
        let mut tally = script_counts(history);

        self.set_looking(true);
        // A frame is a function of the clock and the inputs (`Client::frame`), so the pass draws
        // only at the times it reads, once each (`Page::frame_once`).
        self.stops = super::Stops::Events;
        let mut faults = Vec::new();
        // The arrows of the last frame the frame checks ran on, for "lines hold".
        let mut kept: Vec<KeptArrow> = Vec::new();
        let mut line_pairs = 0;
        let mut life_anchors = game_probe::agent::LifeAnchors::default();
        let mut face_retention = game_probe::agent::FaceRetention::default();
        let mut named: Vec<Vec<Subject>> = vec![Vec::new(); found.len()];
        let mut targets = Targets::new();
        let mut window = visibility::Window::new(&judged);
        if sampling == Sampling::UntilSettled {
            window.settle_early(&judged, &sampled);
        }
        for &t in &all {
            if !(checked.contains(&t) || naming.contains(&t) || window.needs(&judged, t)) {
                continue;
            }
            self.advance_to(t);
            let mut context = self.context();
            context.at = t;
            let size = self.size;
            self.frame_once();
            let frame = self.client.last_frame();
            let visibility = Visibility::new(frame);
            if checked.contains(&t) {
                observe(frame);
                game_probe::agent::face_check::check_frame(&face_checks, frame, t, &mut faults);
                life_anchors.check(frame, &context, &mut tally, &mut faults);
                if scope == Scope::Every {
                    face_retention.check(frame, &context, &mut tally, &mut faults);
                    let judged_nav =
                        self.check_targets(&visibility, &context, &mut targets, &mut faults);
                    tally.add(Rule::Navigable, judged_nav);
                    let buttons = self.check_beside_pass(&context, &mut faults);
                    tally.add(Rule::BesidePass, buttons);
                    tally.frame(frame, &context);
                    game_probe::agent::count_frame(&mut tally, frame);
                    let held = check_and_keep_arrows(frame, &context, &mut kept, &mut faults);
                    tally.add(Rule::LinesHold, held);
                    line_pairs += usize::from(held != 0);
                }
            }
            if sampled.contains(&t) {
                window.sample(&mut judged, history, &visibility, t, size, audit);
            }
            if naming.contains(&t) {
                record_named(&mut named, &found, frame, t);
            }
        }
        if window.undecided(&judged, history, audit) {
            return None;
        }
        let mut faults = unique(faults.into_iter().chain(self.missing_character_fault()));
        faults.extend(found.iter().zip(named).map(|(f, e)| fault(f, e)));
        check_shown_steps(&judged, history, audit, &mut tally, &mut faults);
        faults.sort_by_key(|fault| fault.at);
        Some(Checked {
            faults,
            frames: all.len(),
            visibility_only_frames,
            line_pairs,
            judged: tally,
        })
    }

    /// Runs the checks of what the pointer and the arrow keys reach on the last drawn frame, with
    /// the other checks that share their list of targets, and returns how many targets
    /// "navigable" judged. `targets` holds what the frames before it found.
    fn check_targets(
        &self,
        visibility: &Visibility<'_>,
        context: &Context,
        targets: &mut Targets,
        faults: &mut Vec<Fault>,
    ) -> usize {
        let frame = visibility.frame();
        let Targets {
            list,
            listing,
            scratch,
            navigated,
            reached,
        } = targets;
        self.client.focus_targets_into(list, listing);
        let skip_reachable =
            listing.cache_hit() && *reached == Some((context.checks.target_points, false));
        let before_len = faults.len();
        let mut reuse = kit_probe::agent::checks::ReachableReuse {
            skip_reachable,
            overlaps: listing.resting_overlaps(frame),
            free_rects: listing.resting_free_rects(frame),
            scratch,
        };
        faults.extend(check_with(visibility, context, &mut reuse));
        if !skip_reachable {
            self.check_pointer_route_with(context, listing.resting_overlaps(frame), faults);
            let had = (faults[before_len..].iter()).any(|f| f.rule == Rule::Reachable);
            *reached = Some((context.checks.target_points, had));
        }
        self.check_navigation_listed(context, faults, list, listing, navigated)
    }

    fn missing_character_fault(&self) -> Option<Fault> {
        self.missing_character.map(|(at, font)| Fault {
            rule: Rule::Drawn,
            elements: Vec::new(),
            at,
            message: format!(
                "Laid-out text used glyph 0 (missing character) from font file {font}"
            ),
        })
    }

    /// Reports each of a phone's battlefield rows that hides cards it has room for.
    /// Skipped while a script plays: `table.row_window`, `table.rows().collapsed`, and
    /// `table_view` still describe the previous view at rest while `frame` may already
    /// show cards at their next poses during a non-moving step such as `set`.
    fn check_hidden(&self, context: &Context, faults: &mut Vec<Fault>) {
        if !self.client.settled() {
            return;
        }
        let shown = (self.client.table(), self.client.table_view());
        let frame = self.client.last_frame();
        faults.extend(game_probe::agent::hidden_with_room(frame, shown, context));
    }

    fn check_highlight(&self, context: &Context, faults: &mut Vec<Fault>) {
        if let (Some(focus), true) = self.focus()
            && focus.place == kit_frame::frame::Place::Layer
        {
            faults.extend(navigable::clipped_focus(
                self.client.last_frame(),
                focus.id,
                context,
            ));
        }
    }

    /// Checks the last drawn frame using already-listed focus targets and `listing`, and returns
    /// the number of interactive focus targets it judged.
    fn check_navigation_listed(
        &self,
        context: &Context,
        faults: &mut Vec<Fault>,
        targets: &[kit_scene::targets::Target],
        listing: &kit_scene::targets::Listing,
        prev_nav: &mut Option<(Option<usize>, usize, bool)>,
    ) -> usize {
        let frame = self.client.last_frame();
        self.check_highlight(context, faults);
        self.check_hidden(context, faults);
        let initial = self.client.initial_focus_target(targets);
        // Reuse the previous fault-free result when picking inputs and `initial` match.
        if listing.cache_hit()
            && let Some((prev_initial, prev_judged, false)) = *prev_nav
            && prev_initial == initial
        {
            return prev_judged;
        }
        let overlaps = listing.overlaps_if_valid();
        let found = navigable::navigable_with_overlaps(frame, targets, initial, context, overlaps);
        let had_faults = !found.is_empty();
        faults.extend(found);
        let judged = navigable::judged(frame, targets);
        *prev_nav = Some((initial, judged, had_faults));
        judged
    }

    /// Checks the last drawn frame using the layer's modal scope and returns the number of
    /// interactive focus targets it judged.
    pub(super) fn check_navigation(&self, context: &Context, faults: &mut Vec<Fault>) -> usize {
        let frame = self.client.last_frame();
        self.check_highlight(context, faults);
        self.check_hidden(context, faults);
        let targets = self.client.focus_targets();
        let initial = self.client.initial_focus_target(&targets);
        faults.extend(navigable::navigable(frame, &targets, initial, context));
        navigable::judged(frame, &targets)
    }

    /// Runs every interface check on the present frame, and "lines hold" on it and the frame
    /// whose arrows `kept` holds, then keeps this frame's arrows there for the next. Returns
    /// whether the two frames shared an arrow for "lines hold" to compare.
    ///
    /// # Panics
    ///
    /// When a check finds a fault that `allowed` does not allow, with every fault and the
    /// clock's state.
    pub fn check_since(
        &mut self,
        kept: &mut Vec<KeptArrow>,
        allowed: impl Fn(&Fault) -> bool,
    ) -> bool {
        let context = self.context();
        self.frame();
        let frame = self.client.last_frame();
        let mut faults = game_probe::agent::check(frame, &context);
        self.check_pointer_route(&context, &mut faults);
        self.check_navigation(&context, &mut faults);
        let held = check_and_keep_arrows(frame, &context, kept, &mut faults) != 0;
        if faults.iter().any(|fault| !allowed(fault)) {
            let printed: Vec<String> = faults
                .iter()
                .map(|fault| game_probe::agent::print_fault(fault, &self.name, self.seat, &context))
                .collect();
            panic!("{}", self.error(&printed.join("\n")));
        }
        held
    }

    /// Plants a fault of kind `kind` in the script that plays at `at`, in nanoseconds since the
    /// recording's start, and starts the recording over so that it plays with the fault. It
    /// concerns the step that plays at `at` or, failing that, the next one.
    ///
    /// # Errors
    ///
    /// When no script with a step plays at `at`.
    pub fn plant(&mut self, kind: Planted, at: u64) -> Result<(), DriverError> {
        let (played, _) = self.played();
        let history = played.client.history();
        // A step can run past its script's end (an announcement that moves nothing), and
        // `steps` gives it its whole span, so a script also plays at a time one of its steps
        // does.
        let script = history.iter().enumerate().rev().find(|(_, script)| {
            // A step may outlive its script's end (an announcement that moves nothing), so the
            // script is found by its steps, not by its own span.
            script.start.is_some_and(|start| start <= at)
                && script
                    .steps
                    .iter()
                    .filter_map(|step| script.span(step))
                    .any(|(from, to)| from <= at && at <= to)
        });
        let Some((number, script)) = script else {
            return Err(DriverError(format!(
                "no script with a step plays at t={}ms",
                at / 1_000_000
            )));
        };
        self.plants.push(Plant {
            kind,
            script: number,
            t: script.clock(at).expect("only started scripts are found"),
        });
        self.restart();
        Ok(())
    }

    /// Every step of every script the recording plays with no action taken, in the order the
    /// scripts are given, each with its moment, its verb, and when it begins and ends in real
    /// time. Its middle is the time `moments` gives the step.
    pub fn steps(&mut self) -> Vec<StepMoment> {
        if self.steps.is_none() {
            let _ = self.named_moments();
        }
        self.steps.clone().unwrap_or_default()
    }

    /// Every sound the recording plays with no action taken, in the order the frames list
    /// them, each with the time of the frame that listed it, in nanoseconds since the
    /// recording's start.
    pub fn sounds(&self) -> Vec<(u64, kit_frame::frame::Sound)> {
        self.played().0.heard
    }

    /// The recording played to its end with no action taken, the client keeping a record of its
    /// scripts, and the time of its end.
    pub(super) fn played(&self) -> (Page, u64) {
        let mut played = self.fresh(true);
        let end = played.play_to_end();
        (played, end)
    }
}

fn times(given_at: &[u64], client: &crate::Client, end: u64) -> Vec<u64> {
    schedule::times(
        given_at,
        client.history(),
        client.own_times(),
        (end, client.data().audit.transparent),
    )
}

fn script_counts(history: &[ScriptRecord]) -> agent::Judged {
    let mut tally = agent::Judged::default();
    for script in history {
        steps::count_script(&mut tally, script);
    }
    tally
}

fn record_named(
    named: &mut [Vec<Subject>],
    found: &[game_probe::agent::steps::Found],
    frame: &Frame,
    t: u64,
) {
    for (i, f) in found.iter().enumerate().filter(|(_, f)| f.at == t) {
        named[i] = f.slots.iter().map(|&slot| subject(frame, slot)).collect();
    }
}

/// The object in `slot` as `frame` names it, or by its slot alone if the frame does not draw it.
fn subject(frame: &Frame, slot: usize) -> Subject {
    subject_at(frame, card_of(frame, slot), slot)
}

fn subject_at(frame: &Frame, index: Option<u32>, slot: usize) -> Subject {
    match index {
        Some(index) => Subject {
            locator: locator_of(frame, index),
            rect: bounds(&frame.resolved[index as usize]),
        },
        None => Subject {
            locator: format!("object #{slot}"),
            rect: Rect::default(),
        },
    }
}

/// The fault for `found`, naming `elements` before what is wrong with them.
fn fault(found: &Found, elements: Vec<Subject>) -> Fault {
    let names: Vec<String> = elements.iter().map(Subject::describe).collect();
    let message = if names.is_empty() {
        found.message.clone()
    } else {
        format!("{} {}", names.join(" and "), found.message)
    };
    Fault {
        rule: found.rule,
        elements,
        at: found.at,
        message,
    }
}

/// `faults` with each rule's fault about the same elements kept once, the first. A board with
/// many cards finds many faults in every frame, so the faults already kept are looked up in a
/// set rather than scanned.
fn unique(faults: impl IntoIterator<Item = Fault>) -> Vec<Fault> {
    let mut seen: BTreeSet<(&'static str, Vec<String>)> = BTreeSet::new();
    let mut kept = Vec::new();
    for fault in faults {
        let key = (
            fault.rule.word(),
            fault
                .elements
                .iter()
                .map(|subject| subject.locator.clone())
                .collect(),
        );
        if seen.insert(key) {
            kept.push(fault);
        }
    }
    kept
}

#[doc(hidden)]
pub mod internal_tests {
    use super::{BTreeSet, CheckSchedule, Judged, Verb, schedule};

    pub fn only_visibility_samples_on_the_clock_and_in_a_step_discount_audit_frames() {
        let judged = |from, until| Judged {
            script: 0,
            step: 0,
            verb: Verb::Fly,
            from,
            to: until,
            until,
            samples: Vec::new(),
            subject: None,
            evaluated: false,
            under_opening: false,
        };
        let judged = vec![judged(31, 40), judged(10, 30), judged(12, 18)];
        let sampled = schedule::sampled(judged.iter().map(|step| (step.from, step.until)), 5, 34);
        let checked = BTreeSet::from([10]);
        let naming = BTreeSet::from([15]);
        let all = checked
            .iter()
            .chain(&naming)
            .chain(&sampled)
            .copied()
            .collect();
        let schedule = CheckSchedule {
            checked,
            found: Vec::new(),
            face_checks: Vec::new(),
            judged,
            naming,
            sampled,
            all,
        };
        // `sampled` holds ticks 10, 15, 20, 25 and the final partial tick 34.
        // Checked (10) and fault-naming (15) frames are excluded, leaving 20, 25 and 34.
        assert_eq!(schedule.sampled, BTreeSet::from([10, 15, 20, 25, 34]));
        assert_eq!(schedule.visibility_only_frames(), 3);
    }
}
