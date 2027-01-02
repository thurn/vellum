//! Events and the pipeline every game action goes through (architecture §8.1, §8.2,
//! decision D10).
//!
//! A primitive performs its mutation through here: zone changes get replacement effects,
//! look-back trigger matching with last-known information, execution, a layer refresh, then
//! trigger matching and the sink; every other event is executed by its primitive and then
//! [`settle`]d the same way. The replacement effects are applied by [`replacement`].
//!
//! Implements: none. Coordinates replacement, mutation, and trigger matching for events.

pub use vellum_kernel::cause::{Cause, StackIx, Tag};
pub use vellum_kernel::event::{
    BlockMade, CounterAction, Dealers, DoorChange, Event, EventKind, Impact, Listens, LossCause,
    MatchedEvent, PutBy, Reason, Recipient, ReplacementKind, Replaces, Sink, Tagged, Work,
};

pub use crate::replacement::entry_choice::EntryChange;
pub use crate::zones::tokens::TokenEntry;
use vellum_kernel::stacks::TokenMultiplicity;

use crate::bitboard::Bitboard;
use crate::card::Subtype;
use crate::continuous::layers;
use crate::keywords::madness::{self, Madness};
use crate::layout::{Layout, Queue};
use crate::replacement::{self, discarded};
use crate::state::{Memo, State, Zone};
use crate::table::{Capability, GameTable};
use crate::{
    fixed::Full, ids::Seat, stack::trigger, zone::Place, zones::kept_counters, zones::piles,
};

mod entry_counters;
mod leaving;
mod left;
mod origin;
mod prepare;
mod put;
mod shared;
mod shuffled;
mod tapping;

pub use shared::move_batch_by;
pub(crate) use shared::move_batch_by_owners;
pub(crate) use shared::move_batch_to_by;
pub use shared::move_one_by;
use shared::{assert_none_taken, claim_taken, disown_unmoved, match_shared, putters};
pub(crate) use tapping::{
    as_one_event, interrupt, resume, set_tapped, tap_attacker, tap_together, tap_together_by, untap,
};

mod bottomed;
mod buried;
mod damaged_dead;
mod former_host;
mod prepared;
use prepared::prepare_arrivals;
mod face_down;
use face_down::face_down;
mod start_copy;
mod state_based;
pub(crate) mod then_sacrifice;
mod topped;
use start_copy::start_copy;
use state_based::MoveReasons;
pub use state_based::move_state_based;
pub(crate) use state_based::move_with_exile;
mod linked;
mod moved_triggers;
mod noted_exile;
mod returning;
use moved_triggers::zone_change;
pub(crate) use returning::{return_may_ask, return_waiting};

mod arrive;
pub use arrive::{Entry, Preparation};
pub(crate) use arrive::{arrive, note_put_by};

pub use entry_counters::CountersIf;
pub(crate) use entry_counters::Wanted;
pub use linked::EntryLink;
pub(crate) use put::put_batch;

/// Has each permanent that chose a value as it entered remember it ([`Memo::Chosen`]), once
/// the batch has moved and before the layers or any trigger look at it, and empties the list
/// for the next batch.
#[cold]
#[inline(never)]
fn remember_chosen<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>) -> Result<(), Full> {
    let chosen = std::mem::take(&mut sink.chosen);
    for &(slot, value) in chosen.iter() {
        s.remember(slot, Memo::Chosen(value))?;
    }
    Ok(())
}

/// Executes the remaining steps of the pipeline for an event its primitive has executed:
/// a layer refresh so nothing reads `derived` dirty, trigger matching (§8.2, step 5), and
/// the sink.
pub fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    e: Event<L>,
) -> Result<(), Full> {
    if s.is_derived_stale() {
        refresh_before_triggers(s, t, sink)?;
    }
    trigger::match_event(s, t, &e)?;
    sink.push(e);
    Ok(())
}

/// [`settle`] for an event whose triggers see it as `matched`, which the rules built for it
/// ([`trigger::match_built`]), rather than as the event classifies itself: the life gain of a
/// token stack's lifelink, which is one event for each token.
#[cold]
#[inline(never)]
pub(crate) fn settle_as<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    e: Event<L>,
    matched: &MatchedEvent<L>,
) -> Result<(), Full> {
    if s.is_derived_stale() {
        refresh_before_triggers(s, t, sink)?;
    }
    trigger::match_built(s, t, matched)?;
    sink.push(e);
    Ok(())
}

/// A changed layer input can give a player the city's blessing or an enduring story before this event matches triggers.
#[cold]
#[inline(never)]
pub(crate) fn refresh_before_triggers<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    layers::refresh_stale(s, t, sink)?;
    crate::continuous::bound::settle_unmatched(s, t, sink)?;
    crate::game::designations::check_permanents(s, t, sink)
}

/// Moves one object.
pub fn move_one<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    to: Zone,
    reason: Reason,
) -> Result<(), Full> {
    move_batch(
        s,
        t,
        sink,
        Bitboard::single(slot),
        to,
        reason,
        Entry::default(),
    )
}

/// Moves a set of objects to one zone simultaneously, through the whole pipeline (§8.2).
///
/// 1. Each move is proposed ([`replacement::Move`]), and replacement effects decide the object's
///    destination and how a permanent enters ([`replacement::moving`]). The events are those of
///    the moves as replaced, so a creature exiled instead of being put into a graveyard did
///    not die.
/// 2. Leaves-the-battlefield abilities look back in time
///    (see [CR 603.10a](https://yawgatog.com/resources/magic-rules/#R60310a)): they are matched
///    against the objects as they were, before any of the batch moves, with last-known
///    information captured for their bodies.
/// 3. The moves execute.
/// 4. Layers are recomputed, then enters abilities are matched against the objects as they
///    are on the battlefield, and discard abilities against each card discarded
///    (see [CR 603.6a](https://yawgatog.com/resources/magic-rules/#R6036a)): "Each time an event
///    puts one or more permanents onto the battlefield, all permanents on the battlefield
///    (including the newcomers) are checked for any enters-the-battlefield triggers that
///    match the event."
/// 5. Objects exiled "until" a permanent in the batch left the battlefield return, as one
///    more simultaneous batch (see [CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)):
///    "A second one-shot effect is created immediately after the specified event. This
///    second one-shot effect returns the object to its previous zone."
///
/// The events of all of it are kept as one group ([`Sink::push_joined`]): the batch is one
/// event, and no player can act between it and the return the rules make "immediately
/// after" it, which is told from it by its [`Reason::Return`].
pub fn move_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    objects: Bitboard<L::Slot>,
    to: Zone,
    reason: Reason,
    entry: Entry<L>,
) -> Result<(), Full> {
    move_batch_to(s, t, sink, objects, to, Place::Top, reason, entry)
}

/// [`move_batch`] to a place in a library other than the top.
#[allow(clippy::too_many_arguments)]
pub(crate) fn move_batch_to<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    objects: Bitboard<L::Slot>,
    to: Zone,
    place: Place,
    reason: Reason,
    entry: Entry<L>,
) -> Result<(), Full> {
    move_batch_with_reasons::<L, false>(
        s,
        t,
        sink,
        objects,
        to,
        place,
        MoveReasons {
            ordinary: reason,
            special: None,
        },
        entry,
    )
}

/// The objects of a batch that moves with small queues ([`move_ordered`]).
const FEW: usize = 8;

/// Moves objects together while preserving each object's reason for moving. With `SHARED`, the
/// batch runs the shared-deck steps ([`shared`]); without, a debug build checks that it takes
/// no card from a shared zone, and a shared-deck game with a `PutIntoGraveyard` trigger enters
/// [`shared::untaken`] so cards entering the shared graveyard keep the player who put them
/// there while triggers match.
#[allow(clippy::too_many_arguments)]
fn move_batch_with_reasons<L: Layout, const SHARED: bool>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut objects: Bitboard<L::Slot>,
    to: Zone,
    place: Place,
    reasons: MoveReasons<'_, L::Slot>,
    entry: Entry<L>,
) -> Result<(), Full> {
    if !SHARED && s.shares_zones() && t.listens_anywhere().hears(EventKind::PutIntoGraveyard) {
        return shared::untaken(s, t, sink, objects, to, place, reasons, entry);
    }
    layers::refresh(s, t, sink)?;
    if !SHARED && cfg!(debug_assertions) {
        assert_none_taken(s, objects);
    }
    if L::Multiplicity::SUPPORTED {
        sink.on_top.clear();
        if to == Zone::Graveyard && s.has_stacks() && t.can(Capability::MayDieOntoLibrary) {
            objects = super::destinations::part_for_top(s, t, sink, objects)?;
        }
    }
    // Moving one object needs neither sorting nor scratch space for a full batch. Only a game
    // with a shared library moves with `SHARED`, so there one object goes the way a batch does,
    // which saves compiling the pipeline once more for each layout.
    // A `Large` game's queues have no fixed room to save, so it goes that way too.
    if !SHARED
        && !L::Multiplicity::SUPPORTED
        && let Some(slot) = objects.one_per_stack().sole()
    {
        return move_ordered::<L, 1>(s, t, sink, &[slot], to, place, reasons, entry, SHARED);
    }
    let mut ordered = s.in_game_order(t, objects)?;
    if to == Zone::Graveyard && t.can(Capability::ArrangesGraveyard) {
        s.arrange_for_graveyard(t, ordered.as_mut_slice());
    }
    // Most batches are a few cards: a hand discarded, three cards milled or drawn. The queues are
    // filled with defaults and copied whole, so a room for 128 moves costs such a batch several
    // times what its moves do.
    if !SHARED && !L::Multiplicity::SUPPORTED && ordered.len() <= FEW {
        let ordered = ordered.as_slice();
        return move_ordered::<L, FEW>(s, t, sink, ordered, to, place, reasons, entry, SHARED);
    }
    move_ordered::<L, 128>(
        s,
        t,
        sink,
        ordered.as_slice(),
        to,
        place,
        reasons,
        entry,
        SHARED,
    )?;
    if L::Multiplicity::SUPPORTED {
        sink.on_top.clear();
    }
    Ok(())
}

/// Runs one simultaneous discard batch with its events in the supplied order. Random discard
/// supplies the order of its picks, which the session follows when scripting the flights.
#[cold]
#[inline(never)]
pub(crate) fn discard_in_order<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    ordered: &[L::Slot],
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let reasons = MoveReasons {
        ordinary: Reason::RandomDiscard,
        special: None,
    };
    let (to, place, entry) = (Zone::Graveyard, Place::Top, Entry::default());
    let mut arranged = L::Queue::<L::Slot, 128>::default();
    let ordered = if t.can(Capability::ArrangesGraveyard) {
        for &slot in ordered {
            arranged.push(slot)?;
        }
        s.arrange_for_graveyard(t, arranged.as_mut_slice());
        arranged.as_slice()
    } else {
        ordered
    };
    if s.shares_zones() {
        let before = sink.taker.replace(player);
        let result = move_ordered::<L, 128>(s, t, sink, ordered, to, place, reasons, entry, true);
        sink.taker = before;
        return result;
    }
    move_ordered::<L, 128>(s, t, sink, ordered, to, place, reasons, entry, false)
}

/// A prepared move: the slot, the old and new zones, and how it enters.
type PreparedMove<L> = (
    <L as Layout>::Slot,
    Zone,
    Zone,
    Entry<L>,
    <L as Layout>::Multiplicity,
);

/// Runs the zone-change pipeline for `ordered`, in the steps [`move_batch`] describes. With
/// `shared`, in a game whose players share a library and a graveyard, it first makes the
/// batch's taker the owner of each card it takes out of a shared zone, gives back the cards a
/// replacement effect kept there, and matches the triggers of each card put into a graveyard
/// with the player who put it there, read before the move ([`shared`]).
#[allow(clippy::too_many_arguments)]
fn move_ordered<L: Layout, const N: usize>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    ordered: &[L::Slot],
    to: Zone,
    place: Place,
    reasons: MoveReasons<'_, L::Slot>,
    entry: Entry<L>,
    shared: bool,
) -> Result<(), Full> {
    // Each move as replaced: the object, where it was, where it goes and how it enters. A
    // tuple rather than a `replacement::Move`: the queue is filled with defaults first, and
    // filling it with `replacement::Move`s cost the rollout benchmark 1% more instructions.
    let mut moves: L::Queue<PreparedMove<L>, N> = Default::default();
    let mut returning = Bitboard::EMPTY;
    // The objects a replacement effect puts into their owners' libraries to be revealed and
    // shuffled there ([`shuffled`]). `None` rather than an empty set, because whether a
    // `Large` set is empty is a comparison of its every word.
    let mut shuffled = None;
    // Those it puts on the bottom of their owners' libraries, held in the same way.
    let mut bottomed = None;
    // Those put on top of their owners' libraries by choice, discarded cards among them ([`topped`]).
    let mut topped: Option<Bitboard<L::Slot>> = None;
    let replaces_discard = discarded::may_replace(t, reasons.ordinary);
    // The discarded cards that go on top of a library unrevealed.
    let mut unrevealed: Option<Bitboard<L::Slot>> = None;
    if shared {
        claim_taken(s, sink, ordered, entry);
    }
    if to == Zone::Battlefield {
        prepare::reveal_entering(s, t, sink, ordered, entry);
    }
    // The discarded cards that a madness a rule change gave them exiles. `None` rather than an
    // empty set for the reason `shuffled` is.
    let mut given_madness: Option<Bitboard<L::Slot>> = None;
    // Whether the game has an Aura, which may choose what it enchants as it enters and may be
    // attached to a card in a graveyard: a game with none asks neither below.
    let auras = t.subtypes().has(Subtype::Aura).possible();
    let mut prepare = |s: &mut State<L>, slot| {
        let from = s.object(slot).zone();
        // A token a replacement effect added to those of the batch (see CR 614.1a).
        let added = from == Zone::Nowhere && sink.added.contains(slot);
        let mut entry = if added { entry.of_added() } else { entry };
        if !sink.kinds.is_empty() {
            crate::zones::tokens::enter_as_its_kind(sink, slot, &mut entry);
        }
        if to == Zone::Battlefield {
            entry.face = crate::objects::room::entering(s, t, slot, entry.face);
            // A card that leaves the stack any other way, countered or exiled and returned,
            // was not played as this permanent.
            if reasons.ordinary == Reason::Resolve && from == Zone::Stack {
                entry.played_by = origin::caster(s, t, slot);
            }
        }
        let exile = reasons
            .special
            .is_some_and(|moves| moves.exile.contains(slot));
        let to = if exile { Zone::Exile } else { to };
        let mut proposal = replacement::Move {
            slot,
            from,
            to,
            entry,
            cast: reasons.ordinary == Reason::Resolve,
            shuffle: false,
            end: None,
        };
        let onto_top = if replaces_discard {
            discarded::onto_library_top(s, t, sink, slot, from, to)?
        } else {
            None
        };
        if let Some(top) = onto_top {
            proposal.to = Zone::Library;
            topped.get_or_insert(Bitboard::EMPTY).insert(slot);
            if top == discarded::Top::Unrevealed {
                unrevealed.get_or_insert(Bitboard::EMPTY).insert(slot);
            }
        } else if t.can(Capability::CastResolutionTriggers)
            && let Some(by) =
                madness::into_exile(s, t, sink, slot, from, to, reasons.for_slot(slot))?
        {
            proposal.to = Zone::Exile;
            if by == Madness::Given {
                given_madness.get_or_insert(Bitboard::EMPTY).insert(slot);
            }
        } else if replaces_discard {
            discarded::onto_battlefield(s, t, sink, &mut proposal)?;
        }
        let prepared = prepare::prepare_move(
            s,
            t,
            sink,
            proposal,
            ordered,
            auras,
            &mut shuffled,
            [&mut topped, &mut bottomed],
        )?;
        if prepared.is_some() && proposal.from == Zone::Battlefield {
            returning |= s.waiting_for(slot);
        }
        Ok(prepared)
    };
    if N > 1
        && ordered.len() > 1
        && (replaces_discard
            || to == Zone::Graveyard && t.can(Capability::MayDieOntoLibrary)
            || to == Zone::Battlefield
                && entry.controller.is_none()
                && t.can(Capability::ChoosesAsEnters))
    {
        prepare::prepare_entries::<L, N>(s, ordered, &mut moves, prepare)?;
    } else {
        for &slot in ordered {
            if let Some(m) = prepare(s, slot)? {
                moves.push(m)?;
            }
        }
    }
    if shared {
        disown_unmoved(s, ordered, moves.as_slice());
    }
    if !sink.entered_once.is_empty() {
        let entering = moves.iter().filter(|each| each.2 == Zone::Battlefield);
        super::lasting::use_up(s, sink, entering.map(|each| each.0).collect());
    }
    if !sink.exiled_by.is_empty() {
        super::exiled_by::keep(s, t, &sink.exiled_by)?;
    }
    let asking = if t.can(Capability::OwesSacrifices) {
        then_sacrifice::before(s, t, sink, moves.as_slice())?
    } else {
        Vec::new()
    };
    leaving::look_back(
        s,
        t,
        moves.as_slice(),
        reasons,
        [sink.moved_by, sink.resolving_for],
        &sink.exiled_instead_by,
    )?;
    sink.exiled_instead_by.clear();
    s.record_departing_sources(t, moves.iter().map(|&(slot, ..)| slot))?;
    // The cards of merged or melded permanents going to a graveyard or library, which their
    // owners arrange once the batch has moved ([`piles`]): one AND while no permanent is made
    // of several cards, read before the moves end what the stores hold of them.
    let piles = leaving::piles(s, moves.as_slice());
    // The cards of merged commanders whose owners chose the command zone (see CR 903.9c),
    // read while the memos still say which cards are under which permanent.
    let parts = if State::<L>::KEEPS_COMMAND_ZONE && !sink.parted.is_empty() {
        Some(crate::zones::command::parts(s, sink)?)
    } else {
        None
    };
    // A card that enters a shared graveyard has no owner after the move, so the player who
    // put it there is read now.
    let putters = shared.then(|| putters::<L, N>(s, moves.as_slice(), topped));
    if (shuffled.is_some() || topped.is_some() || bottomed.is_some())
        && matches!(reasons.ordinary, Reason::Discard | Reason::RandomDiscard)
        && let Some(kept) = &mut sink.revealed_discards
    {
        // See CR 701.9c: a card put into a library unrevealed has no characteristics to read.
        let shown = topped.map(|cards| cards & !unrevealed.unwrap_or(Bitboard::EMPTY));
        left::revealed_discards(s, moves.as_slice(), [shuffled, shown, bottomed], kept);
    }
    let arranged = topped::reveal_each(s, sink, [topped, bottomed], unrevealed, moves.as_slice())?;
    let place_of = |slot| bottomed::place_of(bottomed.as_ref(), slot, place);
    let changed = |slot, object, from, to, mult| {
        zone_change(reasons, place_of(slot), slot, object, from, to, mult)
    };
    let shufflers = match shuffled {
        None => crate::PlayerSet::NOBODY,
        Some(shuffled) => shuffled::reveal(s, sink, shuffled, moves.as_slice()),
    };
    // The objects whose counters go with them, read while the layer results still stand.
    let keepers = kept_counters::keepers(s, t, moves.iter().map(|each| (each.0, each.2)));
    let damaged_dead = if t.can(Capability::NamesDamagedDead) {
        damaged_dead::before(s, t, moves.as_slice())
    } else {
        Vec::new()
    };
    // The permanents that note what the batch exiles, read from their abilities before the tallies
    // below may make the layer results stale.
    let exiling = if t.can(Capability::NotesExiled) {
        noted_exile::before(s, t, moves.as_slice(), sink.exiling_face_down)
    } else {
        None
    };
    // The permanents whose effects may go on without them, with who controls each.
    let mut lingering: L::Queue<(L::Slot, Seat), N> = Default::default();
    if t.can(Capability::Lingers) {
        for each in moves.iter().filter(|each| each.1 == Zone::Battlefield) {
            lingering.push_bounded((each.0, s.controller(each.0)));
        }
    }
    // Revolt, void, morbid, descend and the counts of sacrifices and discards read pre-move controllers and types
    // before any tally write marks `derived_dirty` for a static ability that reads a tally in
    // layers. One AND and four
    // loads of the table in a game with no card that asks.
    let left = if left::notes_left(t) {
        left::left_battlefield(s, t, moves.as_slice())
    } else {
        left::Left::NOBODY
    };
    if left::counts_departures(t) {
        left::note_departures(s, t, moves.as_slice(), reasons)?;
    }
    if matches!(reasons.ordinary, Reason::Discard | Reason::RandomDiscard)
        && left::counts_discards(t)
    {
        left::note_discarded(s, t, moves.as_slice())?;
    }
    if left::counts_leaving_graveyards(t) {
        left::note_left_graveyards(s, t, moves.as_slice())?;
    }
    if !left.is_empty() {
        left::flag_left_battlefield(s, t, left);
    }
    // The effects that go on once their permanents have left start here, after everything that reads
    // the layer results as they were, so that nothing sees the board without them.
    for &(slot, you) in lingering.iter() {
        s.start_lingering(t, slot, you)?;
    }
    let first = moves.as_slice().as_ptr();
    // The permanents the batch puts onto the battlefield, in the order they move.
    let mut arrived: L::Queue<L::Slot, N> = Default::default();
    let follows_hosts = t.can(Capability::ReadsFormerAttachments);
    for each in moves.iter() {
        let &(slot, from, dest, entry, mult) = each;
        if auras && from == Zone::Graveyard {
            leaving::unattach_from(s, slot);
        }
        let down = (from == Zone::Stack && entry.face.is_face_down()).then(|| face_down(s, slot));
        // The zone a spell was cast from, which the permanent it becomes remembers too.
        let cast_from = origin::cast_from(s, t, slot, from);
        let caster = (from == Zone::Stack)
            .then(|| origin::caster(s, t, slot))
            .flatten();
        let cast_filters = if caster.is_some() {
            origin::cast_filters(s, t, slot)
        } else {
            0
        };
        let held = origin::held_as_cast(s, t, slot, from);
        let host = if follows_hosts {
            former_host::to_keep(s, moves.as_slice(), slot, from, dest)
        } else {
            None
        };
        if keepers.contains(slot) {
            s.move_object_with_counters(sink, slot, dest, place_of(slot))?;
        } else {
            s.move_object(sink, slot, dest, place_of(slot))?;
        }
        if let Some(host) = host {
            former_host::keep(s, slot, host)?;
        }
        if dest == Zone::Graveyard && buried::asks(t) {
            buried::note(s, t, slot, from)?;
        }
        if dest == Zone::Battlefield {
            let permanent = s
                .permanent_at(slot)
                .expect("an object just moved onto the battlefield");
            arrive(s, t, permanent, entry)?;
            if sink.put_by.is_some() {
                note_put_by(s, sink, permanent)?;
            }
            if from == Zone::Nowhere && entry.attach.is_some() {
                crate::actions::attach::stop_being_a_creature(s, t, permanent)?;
            }
            // See CR 702.37c: "When the spell resolves, it enters the battlefield with the
            // same characteristics the spell had." Its controller still pays its morph cost.
            if let Some(memos) = down {
                memos.remember(s, slot)?;
            }
            origin::remember(s, t, slot, from, cast_from, caster, cast_filters)?;
            if !sink.copies.is_empty() {
                start_copy(s, t, sink, permanent)?;
            }
            if held != 0 {
                origin::remember_held(s, t, slot, held)?;
            }
            // After the copy starts: a copy has the face of what it copies, which the card
            // that entered may not have.
            crate::keywords::echo::entered(s, t, permanent)?;
            crate::continuous::control::entered(s, t, slot)?;
            arrived.push_bounded(slot);
        }
        sink.push_joined(changed(slot, s.object_ref(slot), from, dest, mult), || {
            !std::ptr::eq(each, first)
        });
        if dest == Zone::Exile
            && let Some((kind, amount)) = entry.counters
        {
            let current = s
                .current(s.object_ref(slot))
                .expect("an object just exiled");
            sink.push(s.add_counters(current, kind, amount, false)?);
        }
    }
    if let Some(parts) = &parts {
        let place = bottomed.map_or(place, |_| Place::Bottom);
        crate::zones::command::parted(s, t, sink, parts.as_slice(), place)?;
    }
    for arranged in arranged.into_iter().flatten() {
        topped::settle(s, sink, arranged)?;
    }
    if !shufflers.is_empty() {
        shuffled::shuffle(s, t, sink, shufflers)?;
    }
    if !sink.copied_counters.is_empty() {
        super::entering::copied_counters::put_waiting(s, sink)?;
    }
    if !sink.chosen.is_empty() {
        remember_chosen(s, sink)?;
    }
    for (slot, chosen, by) in std::mem::take(&mut sink.chosen_secretly) {
        s.choose_secretly(slot, chosen, by)?;
    }
    if !sink.chosen_permanents.is_empty() {
        super::entering::remember_permanents(s, t, sink)?;
    }
    if !sink.emblems.is_empty() {
        super::entering::as_enters::give_emblems(s, t, sink)?;
    }
    if !sink.exiled.is_empty() {
        super::entry_choice::link_exiled(s, t, sink)?;
    }
    if arrived.len() > 1 {
        layers::refresh(s, t, sink)?;
        crate::continuous::arrival_timestamps::order(s, t, arrived.as_slice())?;
        layers::refresh(s, t, sink)?;
        crate::game::designations::check_permanents(s, t, sink)?;
    } else if s.is_derived_stale() {
        refresh_before_triggers(s, t, sink)?;
    }
    if !arrived.is_empty() && t.can(Capability::NotesPutters) {
        let entries = moves
            .iter()
            .map(|&(slot, from, dest, entry, _)| (slot, from, dest, entry.controller));
        trigger::put_by::note(s, sink.taker, entries, reasons.ordinary)?;
        if !asking.is_empty() {
            then_sacrifice::after(s, t, &asking, arrived.as_slice())?;
        }
    }
    if !arrived.is_empty() && left::counts_entered(t) {
        left::note_entered(s, t, arrived.as_slice())?;
        if t.tallies().notes_putters() {
            put::note(s, t, sink.taker, moves.as_slice(), reasons.ordinary)?;
        }
        // The count may turn on an "as long as", which the triggers matched below read.
        if s.is_derived_stale() {
            refresh_before_triggers(s, t, sink)?;
        }
    }
    if !damaged_dead.is_empty() {
        damaged_dead::note(s, &damaged_dead)?;
    }
    if !piles.is_empty() || s.has_sheets() {
        if buried::asks(t) {
            buried::note_pile(s, t, piles)?;
        }
        piles::open(s, piles);
    }
    if t.can(Capability::Preparation) && !arrived.is_empty() {
        prepare_arrivals(s, t, sink, moves.as_slice())?;
    }
    if t.can_either(Capability::Sectors, Capability::WorldRule) && !arrived.is_empty() {
        crate::sba::world::note_arrivals(s, t, sink, arrived.as_slice())?;
    }
    // A battle's protector is chosen as it enters (see CR 310.9a).
    if t.can(Capability::Battles) && !arrived.is_empty() {
        crate::combat::battles::protect_arrivals(s, t, sink, arrived.as_slice())?;
    }
    if let Some(exiling) = exiling {
        noted_exile::note(s, t, &exiling)?;
    }
    // Preparing arrivals, noting exiled cards or graveyard piles, or choosing a protector can dirty derived
    // results that trigger matching reads.
    if s.is_derived_stale() {
        refresh_before_triggers(s, t, sink)?;
    }
    match &putters {
        None => {
            for &(slot, from, dest, _, mult) in moves.iter() {
                trigger::match_event(s, t, &changed(slot, s.object_ref(slot), from, dest, mult))?;
            }
        }
        Some(putters) => {
            match_shared(s, t, moves.as_slice(), putters.as_slice(), reasons, place)?;
        }
    }
    if t.can(Capability::Rooms) && !arrived.is_empty() {
        crate::objects::room::match_arrivals(s, t, arrived.as_slice())?;
    }
    if !arrived.is_empty() && crate::zones::counters::listened(t) {
        moved_triggers::entered_with_counters(s, t, moves.as_slice())?;
        // A static ability may read how many counters were put, and the triggers below read what
        // the permanents that entered are.
        if s.is_derived_stale() {
            crate::continuous::layers::refresh_stale(s, t, sink)?;
        }
    }
    if matches!(reasons.ordinary, Reason::Discard | Reason::RandomDiscard) {
        if t.can(Capability::CastResolutionTriggers) {
            for &(slot, from, dest, _, _) in moves.iter() {
                if from == Zone::Hand && dest == Zone::Exile {
                    let given = given_madness.is_some_and(|given| given.contains(slot));
                    madness::trigger(s, t, slot, given)?;
                }
            }
        }
        if t.can(Capability::Mayhem) {
            let putters = putters.as_ref().map(Queue::as_slice);
            let discarded = moves.iter().filter_map(|&(slot, from, dest, _, _)| {
                (from == Zone::Hand && dest == Zone::Graveyard).then_some(slot)
            });
            crate::actions::discard::remember(s, discarded, putters)?;
        }
        if replaces_discard {
            let replaced = moves
                .iter()
                .map(|&(slot, from, to, _, n)| (slot, from, to, n));
            discarded::trigger(s, t, replaced)?;
        }
        if let Some(by) = sink.moved_by
            && t.listens_anywhere().hears(EventKind::DiscardedByOpponent)
        {
            let putters = putters.as_ref().map(Queue::as_slice);
            let left_hand = moves.iter().map(|&(slot, from, ..)| (slot, from));
            discarded::by_opponent(s, t, by, left_hand, putters)?;
        }
    }
    if t.can(Capability::BatchedZoneTriggers) {
        moved_triggers::match_moved(
            s,
            t,
            moves.as_slice(),
            putters.as_ref().map(Queue::as_slice),
        )?;
    }
    if t.listens_anywhere().hears(EventKind::PutIntoLibrary) {
        let parts = parts.as_ref().map(Queue::as_slice);
        moved_triggers::match_put_into_library(s, t, moves.as_slice(), parts.unwrap_or_default())?;
    }
    if !arrived.is_empty() && t.can(Capability::BatchedEntries) {
        let entered = (moves.iter()).filter(|each| each.2 == Zone::Battlefield);
        let played = reasons.ordinary == Reason::Play;
        trigger::match_batched_entering(s, t, &entered.map(|each| (each.0, each.1)), played)?;
    }
    if !arrived.is_empty() && t.can(Capability::Saga) {
        crate::saga::match_arrivals(s, t, arrived.as_slice())?;
    }
    if !returning.is_empty() {
        returning::exiler_left(s, t, sink, returning)?;
    }
    if !sink.exiled_by.is_empty() {
        super::exiled_by::finish(s, t, sink)?;
    }
    if !sink.returned_later.is_empty() {
        super::returned_later::finish(s, sink)?;
    }
    Ok(())
}
