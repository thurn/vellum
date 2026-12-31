//! "No more than one creature can attack you each combat."
//! ([`vellum_card::Governed::AttackLimitAgainst`]): how many more creatures can be declared
//! attacking a player. It is a restriction on the declaration of attackers (see [CR 508.1c]): "The
//! active player checks each creature they control to see whether it's affected by any restrictions
//! (effects that say a creature can't attack, or that it can't attack unless some condition is
//! met)." Only creatures that attack the player count, not those that attack a planeswalker they
//! control or a battle they protect, and any number may attack those.
//!
//! In a game with no card that says it, each function here is one test. What a declaration can
//! still obey while a player has room for only so many is found by `requirements::crowded`.
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//!
//! Implements: none. The parent module declares what a creature may attack (CR 508.1).

use vellum_card::{Governed, Players};

use super::attack_cost::attacking;
use super::unattackable::{declared_targets, room};
use super::{attackable, target_of};
use crate::continuous::rule_change::makers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::state::{AttackTarget, Pending, RuleKind, State};
use crate::table::GameTable;

/// Whether a card of the game limits how many creatures can attack a player.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::PlayerAttackersLimited).is_empty()
}

/// Whether such a limit protects one of the defending players now.
pub(super) fn in_force<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    possible(t) && (s.defending_players()).any(|player| player_room(s, t, player).is_some())
}

/// How many more creatures can be declared attacking `player`, if a permanent of theirs limits them.
/// With several, the least number counts. A creature whose target is still to be chosen attacks the
/// first defending player until then, so it is not counted.
#[inline]
pub(crate) fn player_room<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<u64> {
    if possible(t) {
        room_left(s, t, player)
    } else {
        None
    }
}

/// [`player_room`] in a game with a card that says it.
#[cold]
#[inline(never)]
fn room_left<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<u64> {
    let most = makers(s, t, RuleKind::PlayerAttackersLimited)
        .filter(|&(_, _, you)| you == player)
        .filter_map(|(_, id, _)| {
            if let Governed::AttackLimitAgainst(Players::You, most) = t.rule(id).what {
                Some(most)
            } else {
                None
            }
        })
        .min()?;
    let aiming = if let Pending::DeclareAttackers { attacker, .. } = *s.pending() {
        attacker
    } else {
        None
    };
    let there = attacking(s).filter(|slot| {
        Some(slot) != aiming && s.object(slot).attack_target() == Some(AttackTarget::Player(player))
    });
    Some(u64::from(most).saturating_sub(s.each_token(there).count()))
}

/// How many more creatures can be declared attacking `target`, if something limits them.
pub(super) fn room_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    target: AttackTarget<L>,
) -> Option<u64> {
    match target {
        AttackTarget::Player(player) => player_room(s, t, player),
        AttackTarget::Planeswalker(walker) => room(s, t, walker),
        AttackTarget::Battle(_) | AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => {
            None
        }
    }
}

/// Whether the creature in `slot` could attack only what as many creatures as can attack already,
/// so that it can't be declared as an attacker now.
#[cold]
#[inline(never)]
pub(super) fn nowhere_to_attack<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    in_force(s, t)
        && attackable::targets(s, t, slot).is_ok_and(|targets| targets.as_slice().is_empty())
}

/// How many more creatures can be declared as attackers at all, if each thing that can be attacked
/// has room for only so many. `None` if one has not.
#[cold]
#[inline(never)]
pub(super) fn places_left<L: Layout>(s: &State<L>, t: &GameTable) -> Result<Option<u64>, Full> {
    let mut places = 0u64;
    for &opt in declared_targets(s, t)?.as_slice() {
        let Some(room) = target_of(s, opt).and_then(|target| room_at(s, t, target)) else {
            return Ok(None);
        };
        places = places.saturating_add(room);
    }
    Ok(Some(places))
}
