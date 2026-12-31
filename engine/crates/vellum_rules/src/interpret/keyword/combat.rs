//! The instructions that change a combat under way ([`CombatEffect`]).
//!
//! Implements: none. The modules of combat and of each instruction implement their rules.

use vellum_card::{CombatEffect, Objects};

use super::{
    attack_after_control, become_attacking, exchange_blockers, move_blocker, reselect_attack,
    swap_blocks,
};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// Carries out one [`CombatEffect`].
pub(super) fn combat<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: CombatEffect,
) -> Result<Outcome<L>, Stop> {
    match effect {
        CombatEffect::RemoveFromCombat(objects) => Ok(remove_from_combat(run, objects)?),
        CombatEffect::MoveBlocker { blocker } => move_blocker::instruction(run, blocker, false),
        CombatEffect::MayMoveBlocker { blocker } => move_blocker::instruction(run, blocker, true),
        CombatEffect::BecomeAttacking { objects, with } => {
            become_attacking::instruction(run, objects, with)
        }
        CombatEffect::ExchangeBlockers(attackers) => {
            Ok(exchange_blockers::instruction(run, attackers)?)
        }
        CombatEffect::RemoveFromCombatUnblocking(objects) => {
            Ok(move_blocker::remove_unblocking(run, objects)?)
        }
        CombatEffect::SwapWhatTheyBlock(objects) => Ok(swap_blocks::instruction(run, objects)?),
        CombatEffect::EndCombatPhase => {
            let (game, resolving) = run.resolving();
            if crate::turn::end_the_combat_phase(game, resolving)? {
                return Err(Stop::EndCombatPhase);
            }
            Ok(Outcome::NOTHING)
        }
        CombatEffect::PhasesAfterFirst(phases) => Ok(
            crate::turn::second_main::phases_after_first_combat(run.game(), phases)?,
        ),
        CombatEffect::ReselectAttackTarget {
            attackers,
            optional,
        } => reselect_attack::instruction(run, attackers, optional, false),
        CombatEffect::ReselectAttackedPlayer(attackers) => {
            reselect_attack::instruction(run, attackers, true, true)
        }
        CombatEffect::MoveAttackers { attackers, player } => {
            reselect_attack::move_to(run, attackers, player)
        }
        CombatEffect::AttackAfterControl { creatures, player } => {
            Ok(attack_after_control::instruction(run, creatures, player)?)
        }
    }
}

/// [`CombatEffect::RemoveFromCombat`]: "Remove [objects] from combat" (see CR 506.4). One that
/// is neither attacking nor blocking is left as it is. The outcome is those removed.
fn remove_from_combat<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Full> {
    let mut left = run.permanents(objects);
    let mut removed = Bitboard::EMPTY;
    while let Some(permanent) = run.state().next_permanent(&mut left) {
        run.game().state.remove_from_combat(permanent);
        removed.insert(permanent.slot());
    }
    let game = run.game();
    // What a layer gives an attacking or blocking creature ends here.
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    Ok(Outcome::acted_on(run.state(), removed))
}
