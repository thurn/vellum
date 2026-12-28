//! Space sculptor ([CR 702.158]): the creatures assigned to sectors while something has it, and
//! the designations that end once nothing does.
//!
//! Only a game whose table has [`Capability::Sectors`] comes here.
//!
//! Implements: CR 702.158, CR 704.5u
//!
//! [CR 702.158]: https://yawgatog.com/resources/magic-rules/#R702158
//! [`Capability::Sectors`]: crate::table::Capability::Sectors

use vellum_card::{Prompt, Purpose, Sector};
use vellum_kernel::UnsignedNumber as _;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::card::{Keywords, Types};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::SlotId as _;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Pending, State, Zone};
use crate::table::GameTable;
use crate::zones::tokens::reclaim_token_slots;
use crate::zones::tokens::stack::split_one;

/// The players who control a permanent with space sculptor, but for those in `besides`.
fn sculptors<L: Layout>(s: &State<L>, besides: Bitboard<L::Slot>) -> PlayerSet {
    let mut players = PlayerSet::NOBODY;
    for (slot, d) in s.permanents_with_derived() {
        if d.keywords.contains(Keywords::SPACE_SCULPTOR) && !besides.contains(slot) {
            players.insert(d.controller);
        }
    }
    players
}

/// Whether an ability on the stack has a source with space sculptor. A source that has left is
/// read as it last was, or as its card says where nothing was kept of it.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the printed face of a source of which nothing else was kept"
)]
fn sculptor_ability_waits<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    s.stack().iter().any(|entry| {
        let Some(source) = entry.source() else {
            return false;
        };
        let keywords = if let Some(permanent) = s.permanent(source) {
            s.derived(permanent.slot()).keywords
        } else if let Some(known) = s.last_known(source) {
            known.derived.keywords
        } else {
            t.def(entry.card()).face(entry.face()).keywords
        };
        keywords.contains(Keywords::SPACE_SCULPTOR)
    })
}

/// Ends every sector designation once nothing with space sculptor is left ([CR 702.158b]): "Once
/// a permanent gets a sector designation, it keeps it until no player controls a permanent with
/// space sculptor or an ability whose source has space sculptor." Creatures are then assigned
/// anew if space sculptor comes back.
///
/// [CR 702.158b]: https://yawgatog.com/resources/magic-rules/#R702158b
#[cold]
#[inline(never)]
pub(super) fn end_lost<L: Layout>(s: &mut State<L>, t: &GameTable) {
    if s.has_sectors() && sculptors(s, Bitboard::EMPTY).is_empty() && !sculptor_ability_waits(s, t)
    {
        s.forget_sectors();
    }
}

/// Ends the designations that were lost before the permanents in `arrived` entered together. A
/// spell can exile the only permanent with space sculptor and return it before any state-based
/// action is checked, and the creatures then have no sector (see CR 702.158b).
#[cold]
#[inline(never)]
pub(crate) fn before_arrivals<L: Layout>(s: &mut State<L>, t: &GameTable, arrived: &[L::Slot]) {
    if s.has_sectors()
        && sculptors(s, arrived.iter().copied().collect()).is_empty()
        && !sculptor_ability_waits(s, t)
    {
        s.forget_sectors();
    }
}

/// Asks for the sector of the next creature without one, returning whether there was one
/// ([CR 704.5u]): "If a permanent with space sculptor and any creatures without a sector
/// designation are on the battlefield, each player who controls one or more of those creatures and
/// doesn’t control a permanent with space sculptor chooses a sector designation for each of those
/// creatures they control. Then, each other player who controls one or more of those creatures
/// chooses a sector designation for each of those creatures they control." Players of each group
/// choose in turn order (see CR 101.4). The check that follows an answer finds the next
/// creature.
///
/// The tokens of a stack are assigned one at a time, each taken off the stack to be asked about.
///
/// [CR 704.5u]: https://yawgatog.com/resources/magic-rules/#R7045u
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    let sculptors = sculptors(s, Bitboard::EMPTY);
    if sculptors.is_empty() {
        return Ok(false);
    }
    let (first, then): (Vec<_>, Vec<_>) =
        (s.players_in_turn_order(s.players())).partition(|&player| !sculptors.contains(player));
    let next = first.into_iter().chain(then).find_map(|player| {
        s.permanents_with_derived()
            .find(|&(slot, d)| {
                d.controller == player
                    && d.types.contains(Types::CREATURE)
                    && s.sector_of(slot).is_none()
            })
            .map(|(slot, _)| slot)
    });
    let Some(creature) = next else {
        return Ok(false);
    };
    // A stack can hold more tokens than there are free slots. Those already assigned to one sector
    // are alike, so they share a slot again when none is free.
    if s.multiplicity(creature) > 1
        && !L::Slot::pool().any(|slot| s.object(slot).zone() == Zone::Nowhere)
    {
        reclaim_token_slots(s, t, sink, Bitboard::single(creature))?;
    }
    let creature = split_one(s, sink, creature)?;
    s.ask(Pending::ChooseSector { creature });
    Ok(true)
}

/// The question of [`Pending::ChooseSector`]: the controller of the creature in `slot` chooses
/// alpha, beta or gamma, numbered as [`Sector::ALL`] lists them.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(s: &State<L>, slot: L::Slot) -> Result<Decision<L>, Full> {
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for sector in Sector::ALL {
        list.push(Opt::Number(L::Count::from(sector as u8)))?;
    }
    let prompt = Prompt::new(Purpose::Sector);
    let player = s.controller(slot);
    Ok(Decision::options(player, DecisionKind::Mode, list, prompt).about(Bitboard::single(slot)))
}

/// Answers [`Pending::ChooseSector`]: the creature in `slot` is assigned to the sector `opt`
/// numbers.
#[cold]
#[inline(never)]
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    slot: L::Slot,
    opt: Option<Opt<L>>,
) -> Result<(), Full> {
    let Some(Opt::Number(number)) = opt else {
        unreachable!("a sector is chosen by its number");
    };
    let sector = Sector::from_index(number.to_u8_saturating()).expect("one of the three sectors");
    s.settle_question();
    s.assign_sector(slot, sector)
}
