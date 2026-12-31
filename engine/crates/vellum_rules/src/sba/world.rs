//! The world rule ([CR 704.5k]), the state-based action that leaves only the newest permanent with
//! the supertype world on the battlefield, whoever controls the others.
//!
//! Only a game whose table has [`Capability::WorldRule`] comes here.
//!
//! Implements: CR 205.4f, CR 704.5k
//!
//! [CR 704.5k]: https://yawgatog.com/resources/magic-rules/#R7045k
//! [`Capability::WorldRule`]: crate::table::Capability::WorldRule

use crate::bitboard::Bitboard;
use crate::card::Supertypes;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// The permanents that have the supertype world. A phased-out one is not among them, for it "is
/// treated as though it does not exist" (see CR 702.26b).
fn worlds<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    s.permanents_with_derived()
        .filter(|(_, d)| d.supertypes.contains(Supertypes::WORLD))
        .map(|(slot, _)| slot)
        .collect()
}

/// Notes which permanents have just got the supertype world, all of them at the same time, and
/// which have lost it. Permanents enter together, or become copies together, as one event, and the
/// next instruction of the same spell may have more do so before state-based actions are checked,
/// so this comes after each of those as well as in the check.
#[cold]
#[inline(never)]
pub(crate) fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    s.rank_worlds(worlds(s))
}

/// What the game notes as the permanents in `arrived` have entered together: the sectors that ended
/// before they did, and which of them are world permanents. Only a game with
/// [`Capability::Sectors`] or [`Capability::WorldRule`] asks.
#[cold]
#[inline(never)]
pub(crate) fn note_arrivals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    arrived: &[L::Slot],
) -> Result<(), Full> {
    if t.can(Capability::Sectors) {
        super::sectors::before_arrivals(s, t, arrived);
    }
    if t.can(Capability::WorldRule) {
        note(s, t, sink)?;
    }
    Ok(())
}

/// Adds to `graveyard` the permanents that the world rule puts there ([CR 704.5k]): "If two or more
/// permanents have the supertype world, all except the one that has had the world supertype for the
/// shortest amount of time are put into their owners' graveyards. In the event of a tie for the
/// shortest amount of time, all are put into their owners' graveyards. This is called the 'world
/// rule.'" It is this action that the supertype stands for ([CR 205.4f]): "Any permanent with the
/// supertype "world" is subject to the state-based action for world permanents".
///
/// The tokens of a stack are as many permanents, which got the supertype at the same time. None of
/// them is destroyed or sacrificed, so an indestructible one goes too. The caller performs this with
/// the other state-based actions of the check, simultaneously (see CR 704.3).
///
/// [CR 205.4f]: https://yawgatog.com/resources/magic-rules/#R2054f
/// [CR 704.5k]: https://yawgatog.com/resources/magic-rules/#R7045k
pub(super) fn superseded<L: Layout>(
    s: &mut State<L>,
    graveyard: &mut Bitboard<L::Slot>,
) -> Result<(), Full> {
    let worlds = worlds(s);
    s.rank_worlds(worlds)?;
    if s.each_token(worlds).count() < 2 {
        return Ok(());
    }
    let newest = s.newest_worlds(worlds);
    let kept = if s.each_token(newest).count() == 1 {
        newest
    } else {
        Bitboard::EMPTY
    };
    *graveyard |= worlds & !kept;
    Ok(())
}
