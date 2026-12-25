//! The noncombat damage each player's sources of each color dealt this turn
//! ([`vellum_card::Tally::NoncombatDamage`]).
//!
//! Implements: none. Counts the damage that its parent module deals.

use vellum_card::{Colors, Filter, ManaColor, Words};

use super::as_counters::source_controller;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Count, ObjectRef, State};
use crate::table::{Capability, GameTable};

/// Whose damage of which colors `source` is about to deal ([`dealer`]), if it is noncombat damage
/// in a game with a card that asks.
#[inline]
pub(super) fn before<L: Layout>(
    game: &Game<'_, L>,
    source: ObjectRef<L>,
    combat: bool,
) -> Option<(Seat, Colors)> {
    (!combat && game.table.can(Capability::NoncombatDamageByColor))
        .then(|| dealer(game.state, game.table, source))
}

/// The controller of a source of damage and its colors, as it is or as it last existed (see
/// CR 608.2h). The source is the object that deals the damage ([CR 120.1]): "An object that deals
/// damage is the source of that damage." Out of line: only a game with a card that asks comes here.
///
/// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
#[cold]
#[inline(never)]
fn dealer<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> (Seat, Colors) {
    let known = (!s.is_current(source))
        .then(|| s.last_known(source))
        .flatten();
    let controller = source_controller(s, source);
    let colors = if let Some(row) = known {
        row.derived.colors
    } else {
        // A spell or a card outside the battlefield has no layer results: a filter reads any
        // object's colors where it is.
        (Colors::EACH.into_iter())
            .filter(|&color| {
                Filter::Colors(color).matches(s, t, source.slot, controller, &Words::NONE)
            })
            .fold(Colors::NONE, Colors::union)
    };
    (controller, colors)
}

/// Adds `amount` noncombat damage, already dealt, to what the controller's sources of each of the
/// source's colors dealt this turn: a red and white source's damage counts for both colors, and a
/// colorless source's for none.
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    game: &mut Game<'_, L>,
    (controller, colors): (Seat, Colors),
    amount: L::Count,
) -> Result<(), Full> {
    for (color, one) in ManaColor::ALL.into_iter().zip(Colors::EACH) {
        if colors.contains(one)
            && let Some(count) = Count::noncombat_damage(color)
        {
            game.state.count_by(game.table, count, controller, amount)?;
        }
    }
    Ok(())
}
