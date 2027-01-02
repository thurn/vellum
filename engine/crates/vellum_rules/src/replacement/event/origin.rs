//! What a permanent remembers of where it came from as it enters the battlefield: that its
//! spell was cast, the zone it was cast from, and the zone it was put onto the battlefield from.
//!
//! Implements: none. Coordinates with its parent module, which declares the move's rules.

use vellum_card::{AbilityKind, Condition, Node};

use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Memo, State, Zone};
use crate::table::{Capability, GameTable};

/// The zone the spell in `slot` was cast from, if the object moves from the stack in a game
/// whose permanents remember it. Read before the move, which ends the spell's memos.
#[inline]
pub(super) fn cast_from<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
) -> Option<Zone> {
    if from == Zone::Stack && t.can(Capability::RemembersCastZone) {
        // "You cast it from your hand" is false of a spell taken from the player who did.
        s.cast_from_own(slot)
    } else {
        None
    }
}

/// The player who cast the resolving spell in `slot`, and so played the permanent it becomes (see
/// [CR 608.3a](https://yawgatog.com/resources/magic-rules/#R6083a)), in a game whose permanents
/// remember it. Read before the move, which ends the spell's memos. None for a copy of a spell,
/// which is a token and was not cast (see CR 707.10), though a copy of a card that was cast
/// remembers it (see CR 707.12).
#[inline]
pub(super) fn caster<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<Seat> {
    let cast = t.can(Capability::RemembersCast) && (!s.object(slot).is_token() || s.was_cast(slot));
    cast.then(|| {
        s.spell_taken_from(slot)
            .unwrap_or_else(|| s.controller(slot))
    })
}

/// The caster and counted-cast-filter mask of the resolving spell in `slot`, if it moves from the
/// stack in a game whose permanents remember it. Read before the move, which ends the spell's
/// memos.
#[inline]
pub(super) fn cast_info<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
) -> Option<(Seat, u8)> {
    if from != Zone::Stack {
        return None;
    }
    let caster = caster(s, t, slot)?;
    let filters = if t.tallies().asks_cast_another() {
        s.cast_filters(slot).unwrap_or(0)
    } else {
        0
    };
    Some((caster, filters))
}

/// What held as the spell in `slot` became cast, for an enters ability that asks "if you cast it
/// during your main phase" ([`Memo::HeldAsCast`]): nothing for an object that is no spell, and for
/// a spell another player took, which its controller did not cast. Read before the move, which ends
/// the spell's memos.
#[inline]
pub(super) fn held_as_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
) -> u8 {
    if from == Zone::Stack && t.can(Capability::HeldAsCast) && s.spell_taken_from(slot).is_none() {
        s.conditions_held_as_cast(slot)
    } else {
        0
    }
}

/// Has the permanent in `slot`, just entered and already a copy of what it entered as a copy of,
/// remember what `held` as its spell became cast, if an ability of its own asks.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent entered with (see CR 614.12)"
)]
pub(super) fn remember_held<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    held: u8,
) -> Result<(), Full> {
    let mut asks = false;
    for ability in s.copiable(slot).face(t).abilities {
        if ability.kind() == AbilityKind::Triggered {
            ability.walk(&mut |node| {
                asks |= matches!(node, Node::Condition(Condition::AsCast(_)));
            });
        }
    }
    if asks {
        s.remember_held_as_cast(slot, held)?;
    }
    Ok(())
}

/// Has the permanent in `slot`, which just entered from `from`, remember where it came from.
#[inline]
pub(super) fn remember<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    from: Zone,
    cast_from: Option<Zone>,
    cast_info: Option<(Seat, u8)>,
) -> Result<(), Full> {
    // A permanent spell that resolves becomes the permanent (see CR 608.3).
    if let Some((caster, cast_filters)) = cast_info {
        s.remember_caster(slot, caster, cast_filters)?;
    }
    if let Some(zone) = cast_from {
        s.remember(slot, Memo::CastFrom(zone))?;
    }
    if from != Zone::Stack && t.can(Capability::RemembersEntryZone) {
        s.remember(slot, Memo::EnteredFrom(from))?;
    }
    Ok(())
}
