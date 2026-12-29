//! The effect runs a starting script adds to the show (docs/vellum-3d.md, "Effects").

use std::sync::Arc;

use kit_base::data::effect::SubjectColors;
use kit_base::pose::Pose;
use vellum_protocol::protocol::Mana;
use vellum_protocol::script::{Act, Stream, Subject};

use super::relay::settle;
use super::{LIGHTS, Playing};
use crate::verbs::Interval;
use game_table::table::ability_track;
use kit_fx::effects::EffectRun;

impl Playing {
    /// Adds each of its effect runs not added yet to `effects`, in real time: as the script
    /// starts, and for a script compiled over frames, those of the steps compiled since
    /// (`super::part`), in the order they begin.
    pub(super) fn affect(&mut self, effects: &mut Vec<EffectRun>) {
        let given = self.effects_given.min(self.compiled.effects.len());
        let new = &mut self.compiled.effects[given..];
        settle(new, |run| run.start);
        let runs = &self.compiled.effects[given..];
        let count = self.seen_time().map_or(runs.len(), |at| {
            let through = self.clock(at);
            runs.partition_point(|run| run.start <= through)
        });
        self.effects_given = given + count;
        for run in &self.compiled.effects[given..self.effects_given] {
            let over = self.real_interval(Interval {
                from: run.start,
                to: run.start + run.duration,
            });
            let left_from = self.left_from(run);
            begin(
                effects,
                EffectRun {
                    start: over.from,
                    duration: over.duration(),
                    left_from,
                    ..run.clone()
                },
            );
        }
    }

    /// Where the subject of `run` stood as the run begins, if the run is to stay there. A
    /// finished ability is cut at once and its pose goes with the script, so a run that lasts
    /// longer has to carry the place. An effect that `stays` leaves the card of a spell that
    /// resolves to go on without it.
    fn left_from(&self, run: &EffectRun) -> Option<Pose> {
        let stays = run.definition.stays;
        let track = match game_table::effect::subject(run.on)? {
            Subject::Ability { id } => ability_track(&self.compiled.ability_tracks, id),
            Subject::Object { slot } if stays => self
                .compiled
                .tracks
                .get(usize::from(slot.0))
                .filter(|track| !track.segments().is_empty()),
            Subject::Object { .. } | Subject::Player { .. } => None,
        };
        let pose = track?.pose_at(run.start);
        (stays || pose.opacity <= 0.0).then_some(Pose {
            opacity: 1.0,
            ..pose
        })
    }
}

/// Adds `run` to `effects`, the runs the show holds. As on the web stage
/// (`Effects::begin` in ui/src/stage/effects.ts), a run of the same effect on the same thing
/// gives way to it: one yet to begin is dropped, and one under way ends as `run` begins. When
/// the list is full, `run` replaces the run that ends first, so that it allocates nothing.
fn begin(effects: &mut Vec<EffectRun>, run: EffectRun) {
    effects.retain_mut(|other| {
        if !Arc::ptr_eq(&other.definition, &run.definition) || other.on != run.on {
            return true;
        }
        if other.start >= run.start {
            return false;
        }
        other.duration = other.duration.min(run.start - other.start);
        true
    });
    if effects.len() < LIGHTS {
        effects.push(run);
    } else if let Some(first) = effects
        .iter_mut()
        .min_by_key(|other| other.start + other.duration)
    {
        *first = run;
    }
}

/// The colors `act` carries for its effects' `"subject_colors"` tints, in place of the colors of
/// what they are on: a streak of mana brings its mana's color to the source it leaves and to what
/// it pays for, so that a land of two colors tapped for blue glows blue. Colorless mana carries no
/// color and is tinted colorless.
pub(super) fn carried_colors(act: &Act) -> Option<SubjectColors> {
    if matches!(
        act,
        Act::Streak {
            stream: Stream::Energy,
            ..
        }
    ) {
        return Some(crate::light::streaks::ENERGY_COLOR);
    }
    let Act::Streak {
        stream: Stream::Mana { color, .. },
        ..
    } = act
    else {
        return None;
    };
    Some(match color {
        Mana::White => SubjectColors::WHITE,
        Mana::Blue => SubjectColors::BLUE,
        Mana::Black => SubjectColors::BLACK,
        Mana::Red => SubjectColors::RED,
        Mana::Green => SubjectColors::GREEN,
        Mana::Colorless => SubjectColors::NONE,
    })
}
