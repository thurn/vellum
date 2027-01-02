//! The position a player sees the open decision in, which a resolution or a step paused
//! at a question replays into scratch (architecture §7.3).
//!
//! Implements: none. Shows the positions of paused resolutions and steps.

use super::mana_action;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::observation::Observation;
use crate::replacement::event::Tagged;
use crate::scratch::Scratch;
use crate::stack::resolve;
use crate::state::{Pending, StackEntry, State};
use crate::table::GameTable;
use crate::turn::paused_step;

/// The position a player sees the open decision in. That is the state itself, except while
/// a resolution or a step's turn-based actions are paused (§7.3): the committed state is then
/// the one before they began, so they are replayed into scratch up to their question.
pub fn view<'a, L: Layout>(s: &'a State<L>, t: &GameTable, x: &'a mut Scratch<L>) -> &'a State<L> {
    replay_paused(s, t, x, None, None).unwrap_or(s)
}

/// The events a paused resolution's body executes on its way to its question (§7.3), which
/// [`view`]'s position shows done: the card a loot draws before it asks for the discard, the
/// card an explore reveals before it asks where it goes. None while no resolution is paused.
/// They are executed again, and emitted with their tags, once the answers let the body finish.
pub fn paused_events<L: Layout>(s: &State<L>, t: &GameTable, x: &mut Scratch<L>) -> Vec<Tagged<L>> {
    let mut seen = Vec::new();
    let _ = replay_paused(s, t, x, Some(&mut seen), None);
    seen
}

/// The replayed state at the open question, with the replay's events when requested.
fn replay_paused<'a, L: Layout>(
    s: &State<L>,
    t: &GameTable,
    x: &'a mut Scratch<L>,
    seen: Option<&mut Vec<Tagged<L>>>,
    resolving: Option<&mut Option<(usize, StackEntry<L>)>>,
) -> Option<&'a State<L>> {
    match s.pending() {
        Pending::Resolving(_) => resolve::replay_to_question(s, t, x, seen, resolving).ok(),
        Pending::ManaAction(action) => mana_action::replay(s, t, x, action, seen).ok(),
        Pending::StepActions(_)
        | Pending::TurnStart(_)
        | Pending::ReplacingLoss(_)
        | Pending::Returning(_)
        | Pending::PlayingLand { .. }
        | Pending::ApplyingLegendRule { .. } => paused_step::replay_to_question(s, t, x, seen).ok(),
        Pending::None
        | Pending::PlayOrDraw { .. }
        | Pending::Mulligans
        | Pending::Discard(_)
        | Pending::LegendRule { .. }
        | Pending::EnterPayingLife { .. }
        | Pending::DeclareAttackers { .. }
        | Pending::DeclareBlockers { .. }
        | Pending::CombatDamage { .. }
        | Pending::ExactCombatDamage(_)
        | Pending::Casting(_)
        | Pending::TurningFaceUp { .. }
        | Pending::OrderEntered { .. }
        | Pending::EnterChoosing { .. }
        | Pending::EnterPaying { .. }
        | Pending::EnterCopying { .. }
        | Pending::ManaColor { .. }
        | Pending::Outlet { .. }
        | Pending::ManaType(_)
        | Pending::ManaPrice { .. }
        | Pending::Companion { .. }
        | Pending::CommanderColor { .. }
        | Pending::ExileBeforeShuffle { .. }
        | Pending::CompanionPayment { .. }
        | Pending::CancelDelayedPayment { .. }
        | Pending::EndEffectPayment { .. }
        | Pending::UnlockingDoor { .. }
        | Pending::PlottingTop { .. }
        | Pending::PlayingUnder { .. }
        | Pending::PayingToAttack { .. }
        | Pending::PayingPartsToAttack { .. }
        | Pending::PayingPartsToBlock { .. }
        | Pending::ColorForLife(_)
        | Pending::PayingToBlock { .. }
        | Pending::AgreeToBlock { .. }
        | Pending::AgreeToAttack { .. }
        | Pending::ArrangePiles { .. }
        | Pending::CommandZone { .. }
        | Pending::Exert { .. }
        | Pending::Enlist { .. }
        | Pending::KeepTapped { .. }
        | Pending::LimitUntap { .. }
        | Pending::UntapOfType { .. }
        | Pending::ReplaceDestruction { .. }
        | Pending::ChooseSector { .. }
        | Pending::ChooseProtector { .. } => None,
    }
}

/// What `viewer` sees of the open decision: [`view`]'s position, rooted at the committed
/// state `s` so a search can play on from it.
pub fn observe<'a, L: Layout>(
    s: &'a State<L>,
    t: &GameTable,
    x: &'a mut Scratch<L>,
    viewer: Seat,
) -> Observation<'a, L> {
    Observation::paused(view(s, t, x), s, viewer)
}

/// The observed position and the entry that paused at a question, with its stack position
/// when resolution began. A batch can leave copies on the stack while one resolves.
pub fn observe_with_resolving<'a, L: Layout>(
    s: &'a State<L>,
    t: &GameTable,
    x: &'a mut Scratch<L>,
    viewer: Seat,
) -> (Observation<'a, L>, Option<(usize, StackEntry<L>)>) {
    let mut resolving = None;
    let shown = replay_paused(s, t, x, None, Some(&mut resolving)).unwrap_or_else(|| {
        resolving = None;
        s
    });
    (Observation::paused(shown, s, viewer), resolving)
}
