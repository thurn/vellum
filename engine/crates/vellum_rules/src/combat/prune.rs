//! Removing permanents from combat while combat goes on, after the layers settle.
//!
//! Implements: none. It applies CR 506.4, which the parent module declares.

use crate::card::Types;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{AttackTarget, CombatRole, State};
use crate::table::GameTable;

/// Removes from combat what CR 506.4 removes while combat goes on: "A permanent is removed
/// from combat if it leaves the battlefield, if its controller ... changes, ... if it's a
/// planeswalker that's being attacked and stops being a planeswalker, ... or if it's an
/// attacking or blocking creature that ... stops being a creature". Leaving the battlefield
/// is handled as objects change zones; this handles the rest, after the layers settle.
///
/// [CR 506.4](https://yawgatog.com/resources/magic-rules/#R5064): "A creature that's removed from
/// combat stops being an attacking, blocking, blocked, and/or unblocked creature. A planeswalker or
/// battle that's removed from combat stops being attacked."
///
/// Each change can leave the layer results stale, in a game with a static ability that asks which
/// creatures are attacking, so they are refreshed before the next creature's types are read.
pub(crate) fn prune<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    // A permanent keeps no record of who controlled it as it was declared. An attacker's
    // controller was the attacking player. A blocker's, and an attacked planeswalker's, was a
    // defending player, of which a two-player game has one: with more, a change from one
    // defending player to another is a change this does not see, and so is one between teammates who
    // share their turns.
    let defending = s.defending_players();
    let mut index = 0;
    while let Some(&slot) = s.battlefield().get(index) {
        index += 1;
        let (attacker, target) = match s.object(slot).combat() {
            CombatRole::None => continue,
            CombatRole::Attacking { target, .. } => (true, Some(*target)),
            CombatRole::Blocking { .. } => (false, None),
        };
        let changed = |controller: Seat| {
            if attacker {
                !s.is_active(controller)
            } else {
                !defending.contains(controller)
            }
        };
        // CR 506.4 also removes "an attacking or blocking creature that ... becomes a
        // battle".
        let types = s.derived(slot).types;
        if !types.contains(Types::CREATURE)
            || types.contains(Types::BATTLE)
            || changed(s.controller(slot))
        {
            let permanent = s.permanent_at(slot).expect("a permanent in combat");
            s.remove_from_combat(permanent);
            layers::refresh(s, t, sink)?;
        } else if let Some(target) = target
            && let Some(removed) = match target {
                AttackTarget::Planeswalker(walker) => {
                    let controller = s.controller(walker);
                    if !defending.contains(controller) {
                        Some(taken(s, walker))
                    } else if !s.derived(walker).types.contains(Types::PLANESWALKER) {
                        Some(AttackTarget::RemovedPlaneswalker(controller))
                    } else {
                        None
                    }
                }
                AttackTarget::Battle(battle) => {
                    super::battles::left_combat(s, battle).then_some(AttackTarget::Removed)
                }
                AttackTarget::Player(_)
                | AttackTarget::Removed
                | AttackTarget::RemovedPlaneswalker(_) => None,
            }
        {
            let attacker = s.permanent_at(slot).expect("an attacking permanent");
            s.choose_attacked(attacker, removed);
            layers::refresh(s, t, sink)?;
        }
    }
    Ok(())
}

/// What a creature attacks once the planeswalker in `walker` it attacked has gone to a player
/// who isn't a defending player. Nothing says which player controlled it before: the one
/// defending player of a game of two, or its owner if they are a defending player.
#[cold]
#[inline(never)]
fn taken<L: Layout>(s: &State<L>, walker: L::Slot) -> AttackTarget<L> {
    let defending = s.defending_players();
    let owner = (s.object(walker).owner()).filter(|&owner| defending.contains(owner));
    (defending.sole().or(owner)).map_or(AttackTarget::Removed, AttackTarget::RemovedPlaneswalker)
}
