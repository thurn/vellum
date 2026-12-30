//! Activated abilities that only the opponents of their permanent's controller may activate
//! ([`Ability::opponents_only`]), as "Only your opponents may activate this ability" says, or
//! that any player may ([`Ability::any_player`]), which the usual scan offers their controller, or
//! that only the player whose effect granted them may ([`Ability::only_granter`]), whoever controls
//! the permanent.
//!
//! The usual scan of a priority decision reads the permanents a player controls. This one reads
//! the permanents of the player's opponents for such abilities. All else that activation asks, the
//! timing, the costs and the targets, is asked of the player who would activate the ability.
//!
//! Implements: none. The exception is that of CR 602.2, which the activation steps declare.

use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind, ObjectAbility};
use crate::continuous::rule_change;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::State;
use crate::table::GameTable;

use super::Situation;
use super::activation::{activation_failure, has_no_effect};

/// Whether only the opponents of the controller of the object in `slot` may activate its ability
/// `a`, and `player` is none of them, or only the player whose effect granted it may, and that is
/// another. Of any other ability the scan that lists it asks who
/// controls the object.
#[inline]
pub(super) fn refuses<L: Layout>(
    s: &State<L>,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
) -> bool {
    a.is_for_opponents()
        && (s.controller_or_owner(slot))
            .is_none_or(|controller| !s.opponents_of(controller).contains(player))
        || a.is_for_granter() && s.granter(slot, ability) != Some(player)
        || a.is_for_owner() && s.object(slot).owner() != Some(player)
}

/// Appends the abilities of permanents that the player's opponents control which the player can
/// activate now. Out of line: only a game with such an ability comes here.
#[cold]
#[inline(never)]
pub(super) fn options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    let prunes = TARGETS && s.profile().hides_pointless.contains(player) && t.needy();
    let opponents = s.opponents_of(player);
    let theirs: Bitboard<L::Slot> = (s.permanents_with_derived())
        .filter(|&(_, d)| opponents.contains(d.controller))
        .map(|(slot, _)| slot)
        .collect();
    let offers = |a: &Ability| a.kind() == AbilityKind::Activated && a.is_for_others();
    let theirs = theirs.filter(|slot| s.abilities(t, slot).any(|(_, a)| offers(a)));
    // CR 602.5: "A player can't begin to activate an ability that's prohibited from being
    // activated."
    let prohibited = rule_change::prohibitions(s, t, player);
    let theirs = rule_change::unprohibited(s, t, prohibited, player, theirs);
    Candidates::<L>::extend_options(out, collapse(s, theirs), |out, slot| {
        for (ability, a) in s.abilities(t, slot).filter(|(_, a)| offers(a)) {
            if activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
                && !(prunes && has_no_effect(s, t, slot, ability, a))
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        Ok(())
    })
}
