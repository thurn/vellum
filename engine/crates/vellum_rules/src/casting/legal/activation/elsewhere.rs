//! Activated abilities outside the battlefield, including cards in hand and spells on the stack.
//!
//! Implements: none. Lists activations under the rules its parent module declares.

use super::super::Situation;
use super::{activation_failure, has_no_effect};
use crate::bitboard::Bitboard;
use crate::card::{Ability, AbilityKind};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::plot_top;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{StackEntry, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

/// Cards with their own activated abilities in this zone (see CR 113.6b). Skip the
/// whole zone if no face in the game has one. Grants and exceptions are checked separately.
#[inline]
pub(super) fn printed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    zone: Zone,
) -> Bitboard<L::Slot> {
    if !t.any_activates_in(zone) {
        return Bitboard::EMPTY;
    }
    s.zone(ZoneKey::Of(player, zone))
        .filter(|slot| t.activates_in(s.definition(slot).key(), zone))
}

/// The cards `player` owns in the graveyard, exile and command zone, in a game with an ability
/// that works in one of these zones (see [CR 113.6b]): "An ability that states which zones it
/// functions in functions only from those zones." A game with an effect that gives cards such an
/// ability is one too. And the top card of their library, where an effect lets them plot it.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
#[cold]
#[inline(never)]
pub(super) fn seldom_used_zones<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Bitboard<L::Slot> {
    // Emblems and plotting from the library can override the printed zones (see
    // `activation_failure`). Keep those candidates for the individual ability checks.
    let mut cards = plot_top::source(s, t, player).map_or(Bitboard::EMPTY, Bitboard::single);
    let mut ordinary = Bitboard::EMPTY;
    if t.can(Capability::ActivatesFromGraveyardOrExile) {
        for zone in [Zone::Graveyard, Zone::Exile] {
            ordinary |= printed(s, t, player, zone);
        }
        cards |= s.emblems_of(player);
        if s.has_command_zone_cards() {
            cards |= s
                .in_zone(Zone::Command)
                .filter(|slot| s.object(slot).owner() == Some(player));
        }
    }
    ordinary | cards.filter(|slot| s.definition(slot).facts(t).activates())
}

/// Appends the abilities of spells on the stack that the player can activate now, as "Any player
/// may activate this ability but only if Lightning Storm is on the stack." allows (see
/// [CR 113.6b]). An ability that says nothing of who may activate it is for the spell's controller
/// (see CR 602.2). Two spells of one card are two candidates whatever they have in common, since
/// what each targets and what is above it differ. Out of line: only a game with such an ability
/// comes here.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
#[cold]
#[inline(never)]
pub(super) fn on_the_stack<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    let prunes = TARGETS && s.profile().hides_pointless.contains(player) && t.needy();
    let offers = |slot, a: &Ability| {
        a.kind() == AbilityKind::Activated
            && a.zones().contains(Zone::Stack)
            && (a.is_for_others() || s.controller_or_owner(slot) == Some(player))
    };
    let spells: Bitboard<L::Slot> = (s.stack().iter())
        .filter_map(StackEntry::spell)
        .map(|spell| spell.slot)
        .filter(|&slot| s.abilities(t, slot).any(|(_, a)| offers(slot, a)))
        .collect();
    if spells.is_empty() {
        return Ok(());
    }
    let prohibited = rule_change::prohibitions(s, t, player);
    let spells = rule_change::unprohibited(s, t, prohibited, player, spells);
    for spell in s.stack().iter().filter_map(StackEntry::spell) {
        let slot = spell.slot;
        if !spells.contains(slot) {
            continue;
        }
        for (ability, a) in s.abilities(t, slot).filter(|&(_, a)| offers(slot, a)) {
            if activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
                && !(prunes && has_no_effect(s, t, slot, ability, a))
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
    }
    Ok(())
}
