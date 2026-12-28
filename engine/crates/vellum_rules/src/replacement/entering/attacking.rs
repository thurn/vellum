//! What a permanent attacks that another permanent's ability has enter tapped and attacking
//! ([`Rewrite::EntersTappedAndAttacking`]).
//!
//! Implements: none. Asks the choice of CR 508.4, which `zones::arrival` owns.

use vellum_card::prompt::{Part, Purpose};
use vellum_card::{Prompt, Rewrite};

use crate::bitboard::Bitboard;
use crate::combat;
use crate::decision::{Decision, DecisionKind};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{ReplacementKind, Sink};
use crate::state::{AttackTarget, State};
use crate::table::GameTable;

/// The player, planeswalker or battle that `controller` chooses for the object in `slot` to enter
/// attacking (see [CR 508.4]): "If a creature is put onto the battlefield attacking, its controller
/// chooses which defending player, planeswalker a defending player controls, or battle a defending
/// player protects it's attacking as it enters the battlefield". It attacks nothing unless
/// `controller` is the attacking player (see [CR 506.3b]): "that creature does enter the
/// battlefield, but it's never considered to be an attacking creature."
///
/// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
/// [CR 506.3b]: https://yawgatog.com/resources/magic-rules/#R5063b
#[cold]
#[inline(never)]
pub(super) fn whom<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    controller: Seat,
) -> Result<Option<AttackTarget<L>>, Full> {
    if !attacks_now(s, controller) {
        return Ok(None);
    }
    let targets = combat::attack_targets(s)?;
    let prompt = Prompt::new(Purpose::Attack).part(Part::Aim);
    let d = Decision::options(controller, DecisionKind::AttackTarget, targets, prompt)
        .about(Bitboard::single(slot));
    let choice = super::super::answer(s, sink, &d)?;
    Ok(d.candidates
        .option(choice)
        .and_then(|target| combat::target_of(s, target)))
}

/// Whether `player` is the attacking player now (see CR 506.2).
fn attacks_now<L: Layout>(s: &State<L>, player: Seat) -> bool {
    combat::in_combat(s.turn().step()) && s.turn().active() == player
}

/// Whether `player` may choose something else for each of several tokens created together to enter
/// attacking, so that they can't enter as one stack. One AND while no permanent changes how others
/// enter.
#[inline]
pub(crate) fn tokens_choose_whom<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<bool, Full> {
    if !(s.replacing()).is_some_and(|r| r.replaces(ReplacementKind::Counters)) {
        return Ok(false);
    }
    each_chooses(s, t, player)
}

/// [`tokens_choose_whom`] while a permanent changes how others enter.
#[cold]
#[inline(never)]
fn each_chooses<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Result<bool, Full> {
    Ok(attacks_now(s, player)
        && super::super::replacements(s, t, ReplacementKind::Counters, |_, _, r| {
            (r.rewrite == Rewrite::EntersTappedAndAttacking).then_some(())
        })
        .next()
        .is_some()
        && combat::attack_targets(s)?.len() > 1)
}
