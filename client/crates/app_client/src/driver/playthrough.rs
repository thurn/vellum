//! Playing a recording through on its own clock to find where each of its moments falls.

use vellum_protocol::protocol::Status;
use vellum_protocol::script::{Edge, Verb};

use super::Page;
use kit_probe::driver::Name;

/// One step of a script, as `Page::steps` lists it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StepMoment {
    /// `step:V.B.S`: the view its script leads to, counted from 1, then its beat and its index
    /// in the beat, counted from 0.
    pub name: Name,
    pub verb: Verb,
    /// The slot of the scene object it moves, if it moves one, which is its card's id in a
    /// frame (`game_probe::agent::steps::card_of`).
    pub subject: Option<usize>,
    /// When it begins, ends, and is halfway through, in nanoseconds since the recording's start.
    pub from: u64,
    pub to: u64,
    pub middle: u64,
}

/// One step of one script, as `just client timeline` prints it: when it begins and ends on its
/// script's own clock, and how its `StepTiming` plays it.
#[derive(Clone, Debug, PartialEq)]
pub struct TimelineStep {
    /// The view its script leads to, counted from 1.
    pub view: usize,
    pub beat: usize,
    pub index: usize,
    pub verb: Verb,
    /// The step's `StepTiming::case`.
    pub case: Option<String>,
    /// When it begins and ends, in nanoseconds on its script's own clock.
    pub from: u64,
    pub to: u64,
    /// Each of the step's `StepTiming::effects`, as its name, the edge it begins at and how far
    /// through the step it begins when that is not an edge.
    pub effects: Vec<(String, Edge, Option<f64>)>,
    /// The sounds it asks for (`sound::cues`). A step the client made itself asks for none:
    /// its verbs (`mark`, `point`, `lift`) have no sound in either client.
    pub sounds: Vec<game_play::sound::Cue>,
    /// Whether the client made the step itself while a prompt was open (`prompts::own`),
    /// rather than the session sending it in a script. Its `view` is then the number of views
    /// given when it played, its `beat` 0, and its times are on the clock of that one beat,
    /// except for a closed prompt's tray letting go, which is placed in the answer's script
    /// (`prompts::OwnRecord`).
    pub own: bool,
}

impl Page {
    /// Plays the recording to its end on its own clock, calling `on_batch` after each settled
    /// batch (or before an overlapping arrival), and returns the final clock.
    fn play_through_with(&mut self, mut on_batch: impl FnMut(&Self)) -> u64 {
        loop {
            // A view with a time of its own arrives while the scripts before it may still
            // play, so the views before it are named at that time rather than at rest.
            if let Some(due) = self.arrival_due() {
                self.advance_until(due, Some(self.released));
            } else {
                self.still();
            }
            if self.client.seen_cards_mounted() {
                let due = self
                    .reply_due()
                    .expect("a settled browser is ready to acknowledge");
                self.advance_to(self.now.max(due));
                continue;
            }
            on_batch(self);
            if self.released >= self.views.len() {
                break;
            }
            let due = (self.arrival_due()).unwrap_or(self.now + self.reply_delay().0);
            self.advance_to(due);
        }
        self.now
    }

    /// Plays the recording to its end on its own clock without materializing moment names,
    /// inspecting prompt status or walking step spans, and returns the final clock. Keeps every
    /// tick, arrival, browser acknowledgement and frame identical to [`Self::play_through`].
    pub(super) fn play_to_end(&mut self) -> u64 {
        self.play_through_with(|_| {})
    }

    /// Plays the recording to its end on its own clock, and returns each moment's time. The
    /// client must keep a record of its scripts (`fresh(true)`), whose spans give the steps'
    /// times.
    pub(super) fn play_through(&mut self) -> Vec<(Name, u64)> {
        let mut moments = vec![(Name::Start, 0)];
        let mut prompts = 0;
        let end = self.play_through_with(|page| {
            for view in page.batch..page.released {
                moments.push((Name::View(view as u32 + 1), page.now));
                if matches!(page.views[view].view.status, Status::Deciding { .. }) {
                    prompts += 1;
                    moments.push((Name::Prompt(prompts), page.now));
                }
                page.step_moments(view, &mut moments);
            }
        });
        moments.push((Name::End, end));
        moments
    }

    /// Adds a moment for each step of the script of `view` (counted from 0) at the middle of the
    /// span the client played it over. The client is given one script with each view, in order,
    /// and keeps a record of each from the start, so the view's index is its script's.
    fn step_moments(&self, view: usize, moments: &mut Vec<(Name, u64)>) {
        let Some(record) = self.client.history().get(view) else {
            return;
        };
        let number = view as u32 + 1;
        for step in &record.steps {
            let Some((from, to)) = record.span(step) else {
                continue;
            };
            let name = Name::Step(number, step.beat as u32, step.index as u32);
            moments.push((name, from + (to - from) / 2));
        }
    }

    /// Every step of every script the recording plays with no action taken, in the order the
    /// scripts are given, with the timing the same view's script gives it entry by entry; then
    /// every step the client made itself while a prompt was open, in the order it made them.
    pub fn timeline(&mut self) -> Vec<TimelineStep> {
        let (played, _) = self.played();
        let mut out = Vec::new();
        for (number, script) in played.client.history().iter().enumerate() {
            let timing = self
                .views
                .get(number)
                .and_then(|update| update.view.script.as_ref());
            // Timing entries run through every step of the first beat, then of the second.
            let first: Vec<usize> = timing
                .map(|script| {
                    script
                        .beats
                        .iter()
                        .scan(0, |sum, beat| {
                            let at = *sum;
                            *sum += beat.len();
                            Some(at)
                        })
                        .collect()
                })
                .unwrap_or_default();
            for step in &script.steps {
                let entry = first
                    .get(step.beat)
                    .and_then(|&at| timing?.timing.get(at + step.index));
                out.push(TimelineStep {
                    view: number + 1,
                    beat: step.beat,
                    index: step.index,
                    verb: step.verb,
                    case: entry.and_then(|timing| timing.case.clone()),
                    from: step.from,
                    to: step.to,
                    effects: entry.map_or_else(Vec::new, |timing| {
                        timing
                            .effects
                            .iter()
                            .map(|effect| (effect.name.clone(), effect.when, effect.into))
                            .collect()
                    }),
                    sounds: step.cues.iter().flatten().copied().collect(),
                    own: false,
                });
            }
        }
        out.extend(played.client.own_history().iter().map(|step| {
            let timing = step.timing.as_ref();
            TimelineStep {
                view: step.view,
                beat: step.beat,
                index: step.index,
                verb: step.verb,
                case: timing.and_then(|timing| timing.case.clone()),
                from: step.from,
                to: step.to,
                effects: timing.map_or_else(Vec::new, |timing| {
                    (timing.effects.iter())
                        .map(|effect| (effect.name.clone(), effect.when, effect.into))
                        .collect()
                }),
                sounds: Vec::new(),
                own: true,
            }
        }));
        out
    }
}

pub(super) fn collect_steps(played: &Page) -> Vec<StepMoment> {
    let mut steps = Vec::new();
    // The client is given one script per view, in order, from the first: the script at
    // index `i` of the history leads to view `i + 1`.
    for (number, script) in played.client.history().iter().enumerate() {
        for step in &script.steps {
            let Some((from, to)) = script.span(step) else {
                continue;
            };
            steps.push(StepMoment {
                name: Name::Step(number as u32 + 1, step.beat as u32, step.index as u32),
                verb: step.verb,
                subject: step.subject,
                from,
                to,
                middle: from + (to - from) / 2,
            });
        }
    }
    steps
}
