//! Losses checked before priority.
//!
//! Implements: none. Checks the state-based actions declared by the parent module.

use super::{Causes, end};
use crate::continuous::{layers, rule_change::player_rule_any};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Table};
use crate::replacement::event::{LossCause, Sink};
use crate::state::{CounterKind, RuleKind, State};
use crate::table::{Capability, GameTable};
use vellum_card::PlayerRules;

/// Ends the game if a player has lost.
///
/// [CR 704.5a](https://yawgatog.com/resources/magic-rules/#R7045a): "If a player has 0 or less
/// life, that player loses the game."
///
/// [CR 704.5b](https://yawgatog.com/resources/magic-rules/#R7045b): "If a player attempted to
/// draw a card from a library with no cards in it since the last time state-based actions were
/// checked, that player loses the game."
///
/// [CR 704.5c](https://yawgatog.com/resources/magic-rules/#R7045c): "If a player has ten or
/// more poison counters, that player loses the game." Only a game with a card that uses player
/// counters reads them.
///
/// [CR 704.6c](https://yawgatog.com/resources/magic-rules/#R7046c): "In a Commander game, a
/// player who's been dealt 21 or more combat damage by the same commander over the course of
/// the game loses the game." Only a format with commanders reads it. A player who has left the
/// game is no longer checked, though the damage dealt to them is kept.
///
/// [CR 104.4a](https://yawgatog.com/resources/magic-rules/#R1044a): "If all the players
/// remaining in a game lose simultaneously, the game is a draw."
pub(super) fn check_losses<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    let losses = t.format().losses();
    let mut causes: Causes<L> = Table::filled(None);
    // Each player's cause is their own: the result is the same in any order.
    for player in s.players().in_seat_order() {
        // Several may hold at one check: life is named, then the others.
        causes[player.index()] = if s.player(player).life() <= L::Life::from(losses.life) {
            Some(LossCause::Life)
        } else {
            other_than_life(s, t, player)
        };
    }
    if causes.iter().all(Option::is_none) {
        return Ok(false);
    }
    apply_losses(s, t, sink, causes)
}

/// Why `player` loses besides their life total: the library is named, then poison, then commander
/// damage.
#[inline]
fn other_than_life<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<LossCause<L>> {
    let losses = t.format().losses();
    if losses.empty_library && s.player(player).drew_from_empty() {
        Some(LossCause::Library)
    } else if t.can(Capability::PlayerCounters) && poisoned(s, player, losses.poison) {
        Some(LossCause::Poison)
    } else if let Some(most) = losses.commander_damage
        && State::<L>::KEEPS_COMMAND_ZONE
        && s.most_commander_damage(player) >= most
    {
        Some(LossCause::CommanderDamage)
    } else {
        None
    }
}

/// See [CR 101.2]: "the 'can't' effect takes precedence." A permanent may have
/// entered or left during the last resolution. Read the current rules before
/// applying any of the simultaneous losses. "You don't lose the game for having 0 or less life"
/// removes that reason alone, so a player it protects still loses for another.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[cold]
#[inline(never)]
fn apply_losses<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut causes: Causes<L>,
) -> Result<bool, Full> {
    if !t.rules_of(RuleKind::Player).is_empty() {
        layers::refresh(s, t, sink)?;
        for player in s.players().in_seat_order() {
            if causes[player.index()] == Some(LossCause::Life)
                && player_rule_any(s, t, player, PlayerRules::DONT_LOSE_AT_ZERO_LIFE)
            {
                causes[player.index()] = other_than_life(s, t, player);
            }
            if causes[player.index()].is_some()
                && player_rule_any(s, t, player, PlayerRules::CANT_LOSE_GAME)
            {
                causes[player.index()] = None;
                s.clear_empty_draw(player);
            }
        }
        if causes.iter().all(Option::is_none) {
            return Ok(false);
        }
    }
    end(s, t, sink, &causes);
    Ok(true)
}

/// Whether `player` has at least `most` poison counters (see CR 704.5c). Out of line, so a
/// game with player counters pays for the read only after the life and library tests.
#[cold]
#[inline(never)]
fn poisoned<L: Layout>(s: &State<L>, player: Seat, most: u8) -> bool {
    s.player_counters_of(player, CounterKind::Poison) >= L::Count::from(most)
}
