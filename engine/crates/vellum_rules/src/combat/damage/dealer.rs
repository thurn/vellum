//! The mark of a permanent that has dealt damage, for "as long as it hasn't dealt damage yet", and
//! the record of what dealt damage this turn, for "three or more sources you controlled dealt
//! damage this turn" and "a creature that dealt damage this turn".
//!
//! Implements: none. The damage module declares CR 120.

use crate::combat::stacks;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{Count, ObjectRef, State};
use crate::table::{Capability, GameTable};
use vellum_kernel::Number as _;
use vellum_kernel::memos::ObjectMarks;

/// Marks the permanent `source` as having dealt damage
/// ([`vellum_card::Filter::HasDealtDamage`]), if it is still the permanent that deals it (see
/// CR 400.7: a permanent that left and returned is a new object). Out of line: only a game with
/// a card that asks comes here.
#[cold]
#[inline(never)]
pub(super) fn mark<L: Layout>(s: &mut State<L>, source: ObjectRef<L>) -> Result<(), Full> {
    if s.is_current(source)
        && s.object(source.slot).on_battlefield()
        && !s.marks(source.slot).contains(ObjectMarks::DEALT_DAMAGE)
    {
        s.mark(source.slot, ObjectMarks::DEALT_DAMAGE)?;
    }
    Ok(())
}

/// Has the permanent `source` remember that it dealt combat damage
/// ([`vellum_card::Filter::HasDealtCombatDamage`]), if it is still the permanent that deals it, as
/// [`mark`] does of any damage. Out of line: only a game with a card that asks comes here.
#[cold]
#[inline(never)]
pub(super) fn note_combat<L: Layout>(s: &mut State<L>, source: ObjectRef<L>) -> Result<(), Full> {
    if s.is_current(source) && s.object(source.slot).on_battlefield() {
        s.note_combat_damage_dealt(source.slot)?;
    }
    Ok(())
}

/// The controller of `source`, in a game that counts damage by who controlled its source. It is
/// read before the damage is dealt, which can make the layer results stale.
pub(super) fn controller_to_note<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    source: ObjectRef<L>,
) -> Option<Seat> {
    t.can_either(
        Capability::RecordsDamageSources,
        Capability::DamageByControlledSource,
    )
    .then(|| super::as_counters::source_controller(s, source))
}

/// Records that `source` dealt damage this turn while `player` controlled it, and counts it for
/// them the first time ([`vellum_card::Tally::DamageSources`]). The source may be a spell, or a
/// permanent that has left by the time its ability deals the damage ([CR 120.1]): "An object that
/// deals damage is the source of that damage." Each token of a stack is a source of its own. Only
/// damage that is dealt comes here, after prevention. Out of line: only a game with a card that
/// asks comes here.
///
/// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
#[cold]
#[inline(never)]
pub(super) fn record<L: Layout>(
    game: &mut Game<'_, L>,
    source: ObjectRef<L>,
    player: Seat,
) -> Result<(), Full> {
    let s = &mut *game.state;
    if !game.table.can(Capability::RecordsDamageSources) || !s.note_damage_source(player, source)? {
        return Ok(());
    }
    let sources = if s.is_current(source) {
        stacks::attacker_count(s, source.slot)?
    } else {
        L::Count::ONE
    };
    s.count_by(game.table, Count::DamageSources, player, sources)
}
