//! What the most common filter tests read of an object: its types and its controller. A group of
//! filters ([`super::combined::group`]) asks these inline, without the call for a whole filter.
//!
//! Implements: none. Reads the queries that implement the rules.

use vellum_card::phrases::{ACTIVE_PLAYER, DEFENDING_PLAYERS};
use vellum_card::{Players, Types};

use super::players::{is_for_x, is_seated_beside, owned_by_all};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Derived, State};
use crate::table::{Capability, GameTable};

/// The layers' results for the object in `slot`, if it is a permanent. Always inline: nearly
/// every filter test asks it, and the compiler leaves it out of line as the filters grow, which
/// cost the champion benchmark 1% of its instructions.
#[allow(clippy::inline_always)]
#[inline(always)]
pub(super) fn derived_of<L: Layout>(s: &State<L>, slot: L::Slot) -> Option<&Derived<L>> {
    s.object(slot).on_battlefield().then(|| s.derived(slot))
}

/// Outside the battlefield, read the face directly unless another zone can have layer effects.
/// Test this only in the filters that need characteristics, after checking for a permanent.
#[inline]
pub(super) fn needs_layers<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.reaches_elsewhere() || t.can(Capability::OtherZoneCharacteristics)
}

/// The types that [`vellum_card::Filter::Types`] tests.
#[inline]
pub(super) fn types_of<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Types {
    match derived_of(s, slot) {
        Some(d) => d.types,
        None if needs_layers(s, t) => s.elsewhere(t, slot).types,
        None => s.definition(slot).face(t).types,
    }
}

/// Whether the object in `slot` passes [`vellum_card::Filter::Whose`] for `players`. See CR 108.4a: a card that
/// is no permanent or spell has no controller, and "its owner" is used instead, which is what the
/// query answers ([`State::controller`]). A card in a shared library or graveyard has no owner and
/// is each player's, as for [`vellum_card::Filter::Owned`]. A permanent is in neither, so it is not asked.
#[inline]
pub(super) fn controlled_by<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
    x: u32,
) -> bool {
    if let Players::Who(..) = players {
        return player_by_condition_controls(s, slot, players, you);
    }
    if let Players::NextSeated(of, left) = *players {
        return is_seated_beside(s, slot, (of, left), you, x);
    }
    match derived_of(s, slot) {
        Some(d) => is_for_x(s, players, d.controller, you, x),
        None => {
            is_for_x(s, players, s.object(slot).base_controller, you, x)
                || (s.zones.mask == 0 && owned_by_all(s, slot, players, you, x))
        }
    }
}

/// [`controlled_by`] for the players a condition names. The card table admits three: the defending
/// players of the combat ([`DEFENDING_PLAYERS`], see CR 802.2), the player whose turn it is
/// ([`ACTIVE_PLAYER`], see CR 102.1), and in a target the opponent whose turn it is
/// ([`vellum_card::Filter::ACTIVE_OPPONENT`]).
#[cold]
#[inline(never)]
fn player_by_condition_controls<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    players: &Players,
    you: Seat,
) -> bool {
    let controller = s.controller(slot);
    if *players == ACTIVE_PLAYER {
        return s.turn().active() == controller;
    }
    if *players == DEFENDING_PLAYERS {
        s.defending_players().contains(controller)
    } else {
        super::players::is_active_opponent(s, controller, players, you)
    }
}
