//! Generic frame checks for a standalone story.

use kit_frame::frame::Frame;

use kit_scene::focus_search::initial;
use kit_scene::hit::Scratch;
use kit_scene::targets::{Group, Listing, Scope, focus_targets_into, no_table};

use crate::agent::{Checked, Context, Rule, checks, navigable};

use super::Player;

impl Player {
    /// Checks the story at the supplied times, comparing persistent lines across frames.
    pub fn check(&mut self, times: impl IntoIterator<Item = u64>, context: &Context) -> Checked {
        self.check_observing(times, context, |_| {})
    }

    /// Checks the story and lets an inspector observe each checked frame.
    pub fn check_observing(
        &mut self,
        times: impl IntoIterator<Item = u64>,
        context: &Context,
        mut observe: impl FnMut(&Frame),
    ) -> Checked {
        let mut checked = Checked::default();
        let mut context = context.clone();
        self.look(true);
        let mut kept = Vec::new();
        let mut targets = Vec::new();
        let mut listing = Listing::with_cache();
        let mut reach_scratch = Scratch::default();
        let mut prev_reachable: Option<(f32, bool)> = None;
        let mut prev_nav: Option<(Option<usize>, bool)> = None;
        for time in times {
            self.seek(time);
            context.at = time;
            let frame = self.frame();
            observe(frame);
            checked.frames += 1;
            checked.judged.frame(frame, &context);
            checked.judged.lines(&kept, frame);
            // A story has no table and no modal scope, so every flat control is a target.
            focus_targets_into(frame, Scope::Screen, &no_table, &mut targets, &mut listing);
            let first = initial(&targets, Group::Edge, |_| true, None);
            checked
                .judged
                .add(Rule::Navigable, navigable::judged(frame, &targets));
            let skip_reachable = listing.cache_hit()
                && prev_reachable == Some((context.checks.target_points, false));
            let mut reuse = checks::ReachableReuse {
                skip_reachable,
                overlaps: listing.resting_overlaps(frame),
                free_rects: listing.resting_free_rects(frame),
                scratch: &mut reach_scratch,
            };
            let frame_faults = checks::check_with(frame, &context, &mut reuse);
            if !skip_reachable {
                let had = frame_faults.iter().any(|f| f.rule == Rule::Reachable);
                prev_reachable = Some((context.checks.target_points, had));
            }
            let nav_faults = if listing.cache_hit() && prev_nav == Some((first, false)) {
                Vec::new()
            } else {
                let found = navigable::navigable_with_overlaps(
                    frame,
                    &targets,
                    first,
                    &context,
                    listing.overlaps_if_valid(),
                );
                prev_nav = Some((first, !found.is_empty()));
                found
            };
            for fault in frame_faults
                .into_iter()
                .chain(nav_faults)
                .chain(checks::lines_hold(&kept, frame, &context))
            {
                if !checked.faults.iter().any(|previous| {
                    previous.rule == fault.rule && previous.elements == fault.elements
                }) {
                    checked.faults.push(fault);
                }
            }
            checked.line_pairs += usize::from(checks::arrows_held(&kept, frame) != 0);
            checks::keep_arrows(frame, &mut kept);
        }
        checked
    }
}
