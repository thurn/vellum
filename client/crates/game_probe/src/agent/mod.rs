//! Interface checks and fault reports for game recordings.

mod asking;
mod cards;
pub mod controls;
pub mod face_check;
mod hand;
mod heading;
mod report;
mod rows;
pub mod schedule;
mod shaded;
pub mod soft_lock;
mod stack;
pub mod steps;

pub use asking::{asking_card, asking_control, bare_words};
pub use cards::{FaceRetention, bare_copies, blank_cards};
pub use hand::hand_covered;
pub use heading::heading_sizes;
pub use report::print_fault;
pub use rows::{hidden_with_room, row_overlaps};
pub use shaded::shaded_answers;
pub use stack::stack_covered;

use game_hud::hud::players::orb_name;
use game_table::table::HudAnchor;
use kit_base::geometry::Rect;
use kit_frame::frame::{Frame, NodeRef};
use kit_probe::agent::{Context, Fault, Judged, Rule, Subject, checks};
use vellum_protocol::protocol::Side;

/// Runs the generic frame checks and the checks that need a game frame.
#[must_use]
pub fn check(frame: &Frame, context: &Context) -> Vec<Fault> {
    let mut scratch = kit_scene::hit::Scratch::default();
    check_with(
        &steps::Visibility::new(frame),
        context,
        &mut checks::ReachableReuse {
            skip_reachable: false,
            overlaps: None,
            free_rects: &[],
            scratch: &mut scratch,
        },
    )
}

/// [`check`], reusing prebuilt resting geometry and cache state for `reachable`.
#[must_use]
pub fn check_with(
    visibility: &steps::Visibility<'_>,
    context: &Context,
    reuse: &mut checks::ReachableReuse<'_>,
) -> Vec<Fault> {
    let frame = visibility.frame();
    let mut faults = checks::check_with(frame, context, reuse);
    faults.extend(blank_cards(frame, context));
    faults.extend(bare_copies(frame, context));
    if visibility.opening_up() {
        faults.extend(cards::opening_cards_on_screen(frame, context));
    }
    faults.extend(row_overlaps(frame, context));
    faults.extend(stack_covered(frame, context));
    faults.extend(hand_covered(frame, context));
    faults.extend(asking_card(frame, context));
    faults.extend(asking_control(frame, context));
    faults.extend(bare_words(frame, context));
    faults.extend(heading_sizes(frame, context));
    faults.extend(shaded_answers(frame, context));
    faults
}

/// Counts the elements the game-specific frame checks judge.
pub fn count_frame(tally: &mut Judged, frame: &Frame) {
    tally.add(
        Rule::BlankCard,
        cards::face_up(frame).count() + cards::piles(frame).count(),
    );
    tally.add(Rule::HeadingSizes, heading::count(frame));
    tally.add(Rule::Shaded, shaded::count(frame));
    tally.add(Rule::RowOverlap, rows::row_cards(frame).count());
}

/// Compares the life orb's anchor across frames of a replay. The viewport is fixed, so hand
/// rows, board changes and prompts each leave the orb in the same place.
#[derive(Default)]
pub struct LifeAnchors([Option<Rect>; 2]);

impl LifeAnchors {
    pub fn check(
        &mut self,
        frame: &Frame,
        context: &Context,
        tally: &mut Judged,
        faults: &mut Vec<Fault>,
    ) {
        let mut compared = 0;
        for (side, kept) in [Side::YOU, Side::OPPONENT].into_iter().zip(&mut self.0) {
            let id = HudAnchor::Life(side).id();
            let Some(rect) = frame.anchor_bounds(&NodeRef::Id(id)) else {
                continue;
            };
            let Some(previous) = kept.replace(rect) else {
                continue;
            };
            compared += 1;
            if previous != rect {
                let name = orb_name(side);
                faults.push(Fault {
                    rule: Rule::Jump,
                    elements: vec![Subject {
                        locator: format!("region \"{name}\""),
                        rect,
                    }],
                    at: context.at,
                    message: format!(
                        "{name} moved from ({:.1}, {:.1}) to ({:.1}, {:.1}) points",
                        previous.x, previous.y, rect.x, rect.y
                    ),
                });
            }
        }
        tally.add(Rule::Jump, compared);
    }
}
