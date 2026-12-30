//! The acts of creatures tapped or exiled for something: one that crews a Vehicle, saddles a Mount,
//! pays for teamwork, champions or enlists, and what the state notes of it.
//!
//! Implements: none. The trigger module declares the rules of trigger events (CR 603.2).

use super::super::match_built;
use crate::card::{Ability, Act};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{EventKind, MatchedEvent};
use crate::state::{LinkKind, Memo, ObjectRef, State};
use crate::table::{Capabilities, Capability, GameTable};
use vellum_kernel::Number as _;

/// The act of a crew or saddle ability: `crew` for a crew ability, `saddle` for a saddle
/// ability, `None` for any other ability, whose cost may tap creatures with the same total
/// power but crews and saddles nothing.
pub(super) fn mount_act(ability: &Ability, crew: Act, saddle: Act) -> Option<Act> {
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
    if t.can_any(
        const {
            Capabilities::any_of([
                Capability::ReadsCrewedBy,
                Capability::ReadsCrewerKinds,
                Capability::ReadsMountedBy,
                Capability::CountsCrewPayment,
            ])
        },
    ) {
        remember_mount(s, t, by)?;
    }
    if t.listens_anywhere().hears(EventKind::Acted) {
        creature_tapped(s, t, by)
    } else {
        Ok(())
    }
}

/// Notes what the creature in `by` was tapped for, if the top of the stack is a crew or saddle
/// ability: on the creature, that it crewed or saddled that permanent this turn
/// ([`Memo::Mounted`]), and on a Vehicle that the creature crewed it ([`Memo::CrewedBy`]) and which
/// of the kinds that a card asks about it was then ([`Memo::CrewedByKinds`]). Each is noted once however often the creature is tapped, and only in a game with a card that reads it.
/// The crew ability itself counts the creatures tapped for it ([`State::count_crew_payment`]).
#[cold]
#[inline(never)]
fn remember_mount<L: Layout>(s: &mut State<L>, t: &GameTable, by: L::Slot) -> Result<(), Full> {
    let Some(entry) = s.stack().last() else {
        return Ok(());
    };
    let act = (entry.ability_in(t)).and_then(|a| mount_act(a, Act::Crews, Act::Saddles));
    let (Some(act), Some(mount), player) = (act, entry.object(), entry.controller()) else {
        return Ok(());
    };
    if t.can(Capability::CountsCrewPayment) && act == Act::Crews {
        s.count_crew_payment()?;
    }
    if t.can(Capability::ReadsMountedBy) && !s.linked(LinkKind::Mounted, mount).contains(by) {
        s.remember(by, Memo::linked(LinkKind::Mounted, mount))?;
    }
    if t.can(Capability::ReadsCrewOfThis)
        && act == Act::Crews
        && !s.linked(LinkKind::CrewOf, mount).contains(by)
    {
        s.remember(by, Memo::linked(LinkKind::CrewOf, mount))?;
    }
    if t.can(Capability::ReadsCrewerKinds) && act == Act::Crews && s.is_current(mount) {
        let kinds = s.crewer_kinds_of(t, player, by)?;
        s.remember_crewer_kinds(mount.slot, kinds)?;
    }
    let creature = s.object_ref(by);
    // The Vehicle may be gone by the time a cost is paid; a new object in its slot is not it.
    if t.can(Capability::ReadsCrewedBy)
        && act == Act::Crews
        && s.is_current(mount)
        && !s.linked(LinkKind::Crewed, creature).contains(mount.slot)
    {
        s.remember(mount.slot, Memo::linked(LinkKind::Crewed, creature))?;
    }
    Ok(())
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
    match_built(
        s,
        t,
        &MatchedEvent::Acted {
            act,
            player,
            by: Some(by),
            object,
            before: L::Count::ZERO,
            after: L::Count::ZERO,
            amount: L::Count::ZERO,
        },
    )
}

/// The creature in `by` was just tapped to pay the teamwork cost of the spell being cast, the top
/// of the stack (see CR 702.194a). An ability it triggers goes on the stack above the spell, so it
/// resolves first. A game with no card that listens for acts pays only the test.
#[inline]
pub(crate) fn tapped_for_teamwork<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    by: L::Slot,
) -> Result<(), Full> {
    if !t.can(Capability::WatchesTeamwork) {
        return Ok(());
    }
    let Some(entry) = s.stack().last() else {
        return Ok(());
    };
    let (player, object) = (entry.controller(), entry.object());
    let by = s.object_ref(by);
    match_built(
        s,
        t,
        &MatchedEvent::Acted {
            act: Act::TapsForTeamwork,
            player,
            by: Some(by),
            object,
            before: L::Count::ZERO,
            after: L::Count::ZERO,
            amount: L::Count::ZERO,
        },
    )
}

/// `champion`'s champion ability, which `player` controls, has just exiled `championed` (see
/// CR 702.72c). The exiled permanent is what the trigger's subject is asked about, as it last was
/// ([`State::record_last_known`], which the caller did before exiling it). Its caller tests first
/// that a card of the game listens for acts.
#[cold]
#[inline(never)]
pub(crate) fn championed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    champion: ObjectRef<L>,
    championed: ObjectRef<L>,
) -> Result<(), Full> {
    crate::continuous::layers::rederive(s, t)?;
    match_built(
        s,
        t,
        &MatchedEvent::Acted {
            act: Act::Champions,
            player,
            by: Some(champion),
            object: Some(championed),
            before: L::Count::ZERO,
            after: L::Count::ZERO,
            amount: L::Count::ZERO,
        },
    )
}

/// `attacker` has just enlisted `enlisted`, which was tapped to pay its enlist cost
/// (see [CR 702.154c]): "A creature “enlists” another creature when you pay the cost of the
/// creature’s enlist ability by tapping the other creature." The continuous effects are applied
/// again first, as for [`player_acted`]. Its caller tests first that a card of the game listens
/// for acts.
///
/// [CR 702.154c]: https://yawgatog.com/resources/magic-rules/#R702154c
#[cold]
#[inline(never)]
pub(crate) fn enlisted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    attacker: ObjectRef<L>,
    enlisted: ObjectRef<L>,
) -> Result<(), Full> {
    crate::continuous::layers::rederive(s, t)?;
    match_built(
        s,
        t,
        &MatchedEvent::Acted {
            act: Act::Enlists,
            player,
            by: Some(attacker),
            object: Some(enlisted),
            before: L::Count::ZERO,
            after: L::Count::ZERO,
            amount: L::Count::ZERO,
        },
    )
}
