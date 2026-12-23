//! Act triggers ([`crate::card::TriggerEvent::Acts`]): a player scries, surveils or searches
//! their library; a creature crews a Vehicle or saddles a Mount; a Vehicle or Mount becomes
//! crewed or saddled; day becomes night or night becomes day; a player bends. No
//! [`crate::replacement::event::Event`] says an act, so the rule that performs one raises it
//! here, once the act is done, in a game whose cards listen for acts.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::match_kind;
use crate::card::{Ability, Act};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent};
use crate::state::{Count, LinkKind, Memo, StackEntry, State};
use crate::table::{Capability, GameTable};
use vellum_card::Span;
use vellum_kernel::Number as _;

/// Matches `player` performing `act`, a player's act with no object, against the act triggers
/// of the game. Its callers test first that a card of the game listens for acts
/// (`EventKind::Acted`), so a game without one pays that test alone. A way of bending is first
/// noted for the turn (`Count::Bends`), so that an ability it triggers finds it done.
#[cold]
#[inline(never)]
pub(crate) fn player_acted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    act: Act,
) -> Result<(), Full> {
    if let Some(bend) = act.bend_bit() {
        let done = s.counted(t, Count::Bends, Span::ThisTurn, player);
        if done.to_i64() & i64::from(bend) == 0 {
            s.count_by(t, Count::Bends, player, L::Count::from(bend))?;
        }
    }
    match_kind(
        s,
        t,
        &MatchedEvent::Acted {
            act,
            player,
            by: None,
            object: None,
            before: L::Count::ZERO,
            after: L::Count::ZERO,
        },
    )
}

/// Matches `player` spending mana on a spell so their turn total rose from `before` to
/// `after`, against the expend triggers of the game.
#[cold]
#[inline(never)]
pub(crate) fn expended<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    before: L::Count,
    after: L::Count,
) -> Result<(), Full> {
    match_kind(
        s,
        t,
        &MatchedEvent::Acted {
            act: Act::Expend,
            player,
            by: None,
            object: None,
            before,
            after,
        },
    )
}

/// The act of a crew or saddle ability: `crew` for a crew ability, `saddle` for a saddle
/// ability, `None` for any other ability, whose cost may tap creatures with the same total
/// power but crews and saddles nothing.
fn mount_act(ability: &Ability, crew: Act, saddle: Act) -> Option<Act> {
    if ability.is_crew() {
        Some(crew)
    } else if ability.saddle_value().is_some() {
        Some(saddle)
    } else {
        None
    }
}

/// The creature in `by` was just tapped to pay the cost of the ability being activated, the
/// top of the stack: if that is a crew or saddle ability, the creature crews the Vehicle or
/// saddles the Mount (see [CR 702.122b]: "A creature 'crews a Vehicle' when it's tapped to pay
/// the cost to activate a Vehicle's crew ability."; see [CR 702.171c]: "A creature 'saddles' a
/// permanent as it's tapped to pay the cost to activate a permanent's saddle ability."). One
/// act for each creature tapped, by the player activating, with the Vehicle or Mount as the
/// object that "that Vehicle" names. Its abilities go on the stack above the crew ability,
/// so they resolve first. A game with no card that listens for acts pays only the test.
///
/// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
/// [CR 702.171c]: https://yawgatog.com/resources/magic-rules/#R702171c
#[inline]
pub(crate) fn tapped_for_mount<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    by: L::Slot,
) -> Result<(), Full> {
    if t.can(Capability::ReadsCrewedBy) {
        remember_crewed(s, t, by)?;
    }
    if t.listens_anywhere().hears(EventKind::Acted) {
        creature_tapped(s, t, by)
    } else {
        Ok(())
    }
}

/// Notes on the Vehicle whose crew ability is the top of the stack that the creature in `by`
/// crewed it this turn ([`Memo::CrewedBy`]), once however often it does.
#[cold]
#[inline(never)]
fn remember_crewed<L: Layout>(s: &mut State<L>, t: &GameTable, by: L::Slot) -> Result<(), Full> {
    let Some(entry) = s.stack().last() else {
        return Ok(());
    };
    let crews = entry.ability_in(t).is_some_and(Ability::is_crew);
    let Some(vehicle) = entry.object().filter(|_| crews) else {
        return Ok(());
    };
    let creature = s.object_ref(by);
    // The Vehicle may be gone by the time a cost is paid; a new object in its slot is not it.
    if !s.is_current(vehicle) || s.linked(LinkKind::Crewed, creature).contains(vehicle.slot) {
        return Ok(());
    }
    s.remember(vehicle.slot, Memo::linked(LinkKind::Crewed, creature))
}

/// [`tapped_for_mount`] in a game where a card listens for acts.
#[cold]
#[inline(never)]
fn creature_tapped<L: Layout>(s: &mut State<L>, t: &GameTable, by: L::Slot) -> Result<(), Full> {
    let Some(entry) = s.stack().last() else {
        return Ok(());
    };
    let Some(act) = entry
        .ability_in(t)
        .and_then(|ability| mount_act(ability, Act::Crews, Act::Saddles))
    else {
        return Ok(());
    };
    let (player, object) = (entry.controller(), entry.object());
    let by = s.object_ref(by);
    match_kind(
        s,
        t,
        &MatchedEvent::Acted {
            act,
            player,
            by: Some(by),
            object,
            before: L::Count::ZERO,
            after: L::Count::ZERO,
        },
    )
}

/// The ability of `entry` has just resolved: if it is a crew ability, its Vehicle becomes
/// crewed (see [CR 702.122e]: "'Whenever [this Vehicle] becomes crewed' means 'Whenever a crew
/// ability of [this Vehicle] resolves.'"). A saddle ability's Mount becomes saddled the same way
/// (see CR 702.171b). If it is a firebending ability, its controller firebends
/// (see [CR 702.189b]): "An ability that triggers whenever a player firebends triggers whenever a
/// firebending ability they control resolves." Its callers test first that a card of the game
/// listens for acts.
///
/// [CR 702.122e]: https://yawgatog.com/resources/magic-rules/#R702122e
/// [CR 702.189b]: https://yawgatog.com/resources/magic-rules/#R702189b
#[cold]
#[inline(never)]
pub(crate) fn act_resolved<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    ability: &Ability,
) -> Result<(), Full> {
    if ability.is_firebending() {
        return player_acted(s, t, entry.controller(), Act::Firebends);
    }
    let Some(act) = mount_act(ability, Act::BecomesCrewed, Act::BecomesSaddled) else {
        return Ok(());
    };
    match_kind(
        s,
        t,
        &MatchedEvent::Acted {
            act,
            player: entry.controller(),
            by: None,
            object: entry.object(),
            before: L::Count::ZERO,
            after: L::Count::ZERO,
        },
    )
}
