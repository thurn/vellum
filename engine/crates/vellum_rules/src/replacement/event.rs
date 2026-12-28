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
    CounterAction, DoorChange, Event, EventKind, Impact, Listens, LossCause, MatchedEvent, Reason,
    Recipient, ReplacementKind, Replaces, Sink, Tagged, Work,
};

pub use crate::replacement::entry_choice::EntryChange;
pub use crate::zones::tokens::TokenEntry;
use vellum_kernel::stacks::TokenMultiplicity;
use vellum_kernel::{Attachment, mutate::Arrival, reference::Permanent};

use crate::bitboard::Bitboard;
use crate::card::{CastingKinds, FaceIx, Keywords, Subtype};
use crate::continuous::layers;
use crate::keywords::madness::{self, Madness};
use crate::layout::{Layout, Queue, Small};
use crate::replacement::{self, discarded, entry_choice::Tribute};
use crate::state::{AttackTarget, CounterKind, Memo, State, Tracker, Zone};
use crate::table::{Capability, GameTable};
use crate::{fixed::Full, ids::Seat, stack::trigger, zone::Place, zones::piles};

mod entry_counters;
mod leaving;
mod left;
mod origin;
mod prepare;
mod shared;
mod shuffled;
mod tapping;

pub use shared::move_batch_by;
pub(crate) use shared::move_batch_to_by;
pub use shared::move_one_by;
use shared::{assert_none_taken, claim_taken, disown_unmoved, match_shared, putters};
pub(crate) use tapping::{
    as_one_event, interrupt, resume, set_tapped, tap_attacker, tap_together, tap_together_by, untap,
};

mod bottomed;
mod buried;
mod prepared;
use prepared::prepare_arrivals;
mod face_down;
use face_down::face_down;
mod start_copy;
mod state_based;
mod topped;
use start_copy::start_copy;
use state_based::MoveReasons;
pub use state_based::move_state_based;
pub(crate) use state_based::move_with_exile;
mod linked;
mod moved_triggers;
mod returning;
use moved_triggers::zone_change;
pub(crate) use returning::{return_may_ask, return_waiting};

pub use entry_counters::CountersIf;
pub(crate) use entry_counters::Wanted;
pub use linked::EntryLink;

/// How a permanent enters, as decided by whatever puts it onto the battlefield, before the
/// replacement effects of §8.2 apply.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Entry<L: Layout = Small> {
    pub tapped: bool,
    /// Put onto the battlefield attacking this player or planeswalker
    /// (see [CR 508.4](https://yawgatog.com/resources/magic-rules/#R5084)).
    pub attacking: Option<AttackTarget<L>>,
    /// Under this player's control rather than its owner's.
    pub controller: Option<Seat>,
    /// The face up.
    pub face: FaceIx,
    /// Counters it enters with ("enters with N time counters").
    pub counters: Option<(CounterKind, L::Count)>,
    /// Counters of another kind than [`Entry::counters`] that it enters with too, which
    /// another permanent's replacement gives it ("enters with an additional +1/+1 counter on
    /// it"), so a planeswalker keeps its loyalty and gets them both. Counters of the same kind
    /// are added to [`Entry::counters`] instead. The other kinds an effect gives are here too.
    /// They fill from the front ([`Entry::enters_with`]).
    pub additional: [Option<(CounterKind, L::Count)>; entry_counters::ADDITIONAL],
    /// What the permanent must be, as it would exist on the battlefield, to keep the counters above ([`CountersIf`]). `None` once that is
    /// decided, or when they are given whatever it is.
    pub counters_if: Option<CountersIf>,
    /// The lore counters of a Saga's intrinsic entering replacement (one, unless a replacement
    /// of counters changed the number), which can be placed alongside other entry counters.
    pub saga_lore: L::Count,
    /// An entry replacement gives this permanent the prepared designation (see CR 723.3a).
    pub preparation: Preparation,
    /// The answer to "unless you pay N life" when playing a land. An effect that puts
    /// the land onto the battlefield leaves this unset so the replacement can ask.
    pub pay_life: Option<bool>,
    /// The day or night designation it gives the game as it enters, if the game has neither
    /// ([`vellum_card::Rewrite::BecomesDay`]).
    pub time_of_day: Option<vellum_card::TimeOfDay>,
    /// Life as the permanent enters, before triggered abilities can change it.
    pub noted_life: Option<L::Life>,
    /// Its controller paid, before the move, the cost a replacement that lets it enter only
    /// if paid asks: a land being played pays before it moves ([`replacement::cost_to_enter`]).
    pub cost_paid: bool,
    /// The number of permanents it sacrificed to its devour ability as it entered (see
    /// CR 702.82b), remembered in a game with a card that asks ([`Memo::Devoured`]).
    pub devoured: L::Count,
    /// How many of those passed the filter its face asks about ([`Memo::DevouredMatching`]).
    pub devoured_matching: L::Count,
    /// The times its spell's multikicker or squad cost was paid (see CR 702.33c and
    /// see CR 702.157a), which the permanent remembers ([`Memo::Kicked`]) before any of its enters
    /// abilities checks an intervening "if" that counts them.
    pub kicked: L::Count,
    /// How many creatures convoked its spell (see CR 702.51a), which the permanent remembers
    /// ([`Memo::ConvokedBy`]) before any of its enters abilities reads the number.
    pub convoked: L::Count,
    /// The keywords of the creature cards its spell's delve exiled, which the permanent remembers
    /// ([`Memo::DelvedKeywords`]) before the layers first apply to it.
    pub delved: Keywords,
    /// The object an ability of this permanent is linked to.
    pub link: EntryLink<L>,
    /// The mana value of the permanent its spell's cost returned to its owner's hand, for "X
    /// +1/+1 counters on him, where X is the mana value of the returned creature". Zero for a
    /// permanent whose spell returned none, or that was not cast.
    pub returned: L::Count,
    /// The keywords it gains because its controller declined a counter it might have entered
    /// with: riot's haste (see CR 702.136a). They are carried here because the riot may be
    /// one another permanent grants, which the arriving permanent's face does not say.
    pub otherwise: Keywords,
    /// Whether the opponent chosen for its tribute had it enter with the tribute counters (see
    /// CR 702.104b), which it remembers ([`Memo::TributePaid`]).
    pub tribute: Tribute,
    /// What its spell was cast with ([`Memo`]): paid costs, X (see [CR 107.3m]), and mana spent.
    ///
    /// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
    pub paid: CastingKinds,
    pub x: L::Count,
    pub mana_spent: u32,
    pub color_spent: [L::Count; 6],
    /// How much of that mana each kind of source made, by the marks of the mana
    /// ([`Memo::ManaSpentFrom`]).
    pub spent_from: [L::Count; vellum_kernel::mana_memory::marks::MANA_MARKS],
    /// The object or player an Aura spell attaches to as it resolves (see CR 608.3c).
    pub attach: Option<Attachment<L::Slot>>,
    /// Changes it enters with and keeps as long as it stays ([`vellum_card::PutOnto`]'s
    /// `changed`): it is never on the battlefield without them (see CR 614.12).
    pub changed: Option<EntryChange<L>>,
    /// Creature types that other permanents give it in addition to its own, for as long as it
    /// stays ([`vellum_card::Rewrite::EntersWithCountersAs`]). They fill from the front
    /// ([`Entry::gains`]).
    pub gained: [Option<Subtype>; GAINED],
}

/// The most different creature types that replacements give one entering permanent.
const GAINED: usize = 4;

impl<L: Layout> Entry<L> {
    /// Has it enter as a `subtype` too. One it already gains is not counted twice.
    pub(crate) fn gains(&mut self, subtype: Subtype) -> Result<(), Full> {
        if self.gained.contains(&Some(subtype)) {
            return Ok(());
        }
        let free = self.gained.iter_mut().find(|each| each.is_none());
        *free.ok_or_else(Full::here)? = Some(subtype);
        Ok(())
    }

    /// How a token that a replacement effect adds to the tokens entering this way enters
    /// ([`vellum_card::Rewrite::PlusToken`]): as they do, but with nothing that is each other
    /// token's own, its face, its size, its abilities or what it is attached to.
    fn of_added(self) -> Entry<L> {
        Entry {
            tapped: self.tapped,
            attacking: self.attacking,
            controller: self.controller,
            counters: self.counters,
            ..Entry::default()
        }
    }
}

/// The preparation designation an entry replacement can give an arriving permanent.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Preparation {
    #[default]
    Unprepared,
    Prepared,
}

/// Gives the arriving permanent what it enters with, records its spell memos, and tracks entry.
pub(crate) fn arrive<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
    entry: Entry<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    s.track(t, Tracker::EnteredThisTurn, permanent);
    let arrival = Arrival {
        tapped: entry.tapped,
        attacking: entry.attacking,
        controller: entry.controller,
        face: entry.face,
        counters: entry.counters,
        attach: entry.attach,
    };
    s.arrive(permanent, arrival)?;
    if t.can(Capability::ReadsEntriesSinceTurn) {
        s.note_entered(slot)?;
    }
    if entry.attach.is_some() && t.subtypes().has(Subtype::Equipment).possible() {
        crate::actions::attach::stop_being_a_creature(s, t, permanent)?;
    }
    if let Some(change) = entry.changed {
        super::entry_choice::changed_as_entered(s, t, permanent, change)?;
    }
    if entry.gained[0].is_some() {
        super::entering::gained_types(s, t, permanent, entry.gained)?;
    }
    if entry.additional[0].is_some() {
        entry_counters::additional(s, permanent, entry.additional)?;
    }
    if let Some(life) = entry.noted_life {
        s.remember(
            slot,
            Memo::NotedLife(vellum_kernel::memos::PackedLife(life)),
        )?;
    }
    if let Some(time) = entry.time_of_day {
        crate::turn::day_night::entered_making(s, t, time);
    }
    if entry.saga_lore > L::Count::default() {
        crate::saga::place_entry_lore(s, permanent, entry.saga_lore)?;
    }
    if !entry.paid.is_empty() {
        s.remember(slot, Memo::Paid(entry.paid))?;
    }
    if !vellum_kernel::Number::is_zero(entry.x) {
        s.remember(slot, Memo::X(entry.x))?;
    }
    if entry.mana_spent > 0 {
        crate::casting::remember_mana_spent(s, slot, entry.mana_spent, entry.color_spent)?;
    }
    if entry.spent_from != <[L::Count; _]>::default() {
        crate::casting::remember_mana_sources(s, slot, entry.spent_from)?;
    }
    if !vellum_kernel::Number::is_zero(entry.devoured) {
        super::entry_choice::remember_devoured(s, t, slot, &entry)?;
    }
    if !vellum_kernel::Number::is_zero(entry.kicked) {
        s.remember(slot, Memo::Kicked(entry.kicked))?;
    }
    if !vellum_kernel::Number::is_zero(entry.convoked) {
        s.remember(slot, Memo::ConvokedBy(entry.convoked))?;
    }
    if !entry.delved.is_empty() {
        s.remember_delved(slot, entry.delved)?;
    }
    if let EntryLink::Creator(creator) = entry.link {
        s.remember(slot, Memo::CreatedBy(creator))?;
    } else if let EntryLink::Exiled(from) = entry.link {
        if s.object(slot).is_token() {
            s.share_exiled(from, s.object_ref(slot))?;
        } else {
            s.relink_exiled(from, s.object_ref(slot));
        }
    }
    if !entry.otherwise.is_empty() {
        super::entry_choice::gain_otherwise(s, t, permanent, entry.otherwise)?;
    }
    if entry.tribute == Tribute::Paid {
        s.remember(slot, Memo::TributePaid)?;
    }
    Ok(())
}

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
fn refresh_before_triggers<L: Layout>(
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
    objects: Bitboard<L::Slot>,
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
    // Moving one object needs neither sorting nor scratch space for a full batch. Only a game
    // with a shared library moves with `SHARED`, so there one object goes the way a batch does,
    // which saves compiling the pipeline once more for each layout.
    // A `Large` game's queues have no fixed room to save, so it goes that way too.
    if !SHARED
        && !L::Multiplicity::SUPPORTED
        && let Some(slot) = objects.sole()
    {
        return move_ordered::<L, 1, SHARED>(s, t, sink, &[slot], to, place, reasons, entry);
    }
    let ordered = s.in_game_order(t, objects)?;
    move_ordered::<L, 128, SHARED>(s, t, sink, ordered.as_slice(), to, place, reasons, entry)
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
    if s.shares_zones() {
        let before = sink.taker.replace(player);
        let result = move_ordered::<L, 128, true>(s, t, sink, ordered, to, place, reasons, entry);
        sink.taker = before;
        return result;
    }
    move_ordered::<L, 128, false>(s, t, sink, ordered, to, place, reasons, entry)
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
/// `SHARED`, in a game whose players share a library and a graveyard, it first makes the
/// batch's taker the owner of each card it takes out of a shared zone, gives back the cards a
/// replacement effect kept there, and matches the triggers of each card put into a graveyard
/// with the player who put it there, read before the move ([`shared`]).
#[allow(
    clippy::too_many_arguments,
    clippy::too_many_lines,
    reason = "the pipeline's steps in order, each a few lines, with the shared-deck format's"
)]
fn move_ordered<L: Layout, const N: usize, const SHARED: bool>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    ordered: &[L::Slot],
    to: Zone,
    place: Place,
    reasons: MoveReasons<'_, L::Slot>,
    entry: Entry<L>,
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
    if SHARED {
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
        if replaces_discard && discarded::onto_library_top(s, t, sink, slot, from, to)? {
            proposal.to = Zone::Library;
            topped.get_or_insert(Bitboard::EMPTY).insert(slot);
        } else if t.can(Capability::CastResolutionTriggers)
            && let Some(by) =
                madness::into_exile(s, t, sink, slot, from, to, reasons.for_slot(slot))?
        {
            proposal.to = Zone::Exile;
            if by == Madness::Given {
                given_madness.get_or_insert(Bitboard::EMPTY).insert(slot);
            }
        } else if replaces_discard && discarded::onto_battlefield(s, t, sink, slot, from, to) {
            proposal.to = Zone::Battlefield;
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
    if SHARED {
        disown_unmoved(s, ordered, moves.as_slice());
    }
    if !sink.entered_once.is_empty() {
        let entering = moves.iter().filter(|each| each.2 == Zone::Battlefield);
        super::lasting::use_up(s, sink, entering.map(|each| each.0).collect());
    }
    leaving::look_back(s, t, moves.as_slice(), reasons, sink.moved_by)?;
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
    let putters = SHARED.then(|| putters::<L, N>(s, moves.as_slice(), topped));
    if (shuffled.is_some() || topped.is_some() || bottomed.is_some())
        && matches!(reasons.ordinary, Reason::Discard | Reason::RandomDiscard)
        && let Some(kept) = &mut sink.revealed_discards
    {
        left::revealed_discards(s, moves.as_slice(), [shuffled, topped, bottomed], kept);
    }
    let arranged = topped::reveal_each(s, sink, [topped, bottomed], moves.as_slice())?;
    let place_of = |slot| bottomed::place_of(bottomed.as_ref(), slot, place);
    let changed = |slot, object, from, to, mult| {
        zone_change(reasons, place_of(slot), slot, object, from, to, mult)
    };
    let shufflers = match shuffled {
        None => crate::PlayerSet::NOBODY,
        Some(shuffled) => shuffled::reveal(s, sink, shuffled, moves.as_slice()),
    };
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
    let first = moves.as_slice().as_ptr();
    // The permanents the batch puts onto the battlefield, in the order they move.
    let mut arrived: L::Queue<L::Slot, N> = Default::default();
    for each in moves.iter() {
        let &(slot, from, dest, entry, mult) = each;
        if auras && from == Zone::Graveyard {
            leaving::unattach_from(s, slot);
        }
        let down = (from == Zone::Stack && entry.face.is_face_down()).then(|| face_down(s, slot));
        // The zone a spell was cast from, which the permanent it becomes remembers too.
        let cast_from = origin::cast_from(s, t, slot, from);
        let cast = from == Zone::Stack && origin::was_cast_by_controller(s, t, slot);
        let held = origin::held_as_cast(s, t, slot, from);
        s.move_object(sink, slot, dest, place_of(slot))?;
        if dest == Zone::Graveyard && buried::asks(t) {
            buried::note(s, t, slot, from)?;
        }
        if dest == Zone::Battlefield {
            let permanent = s
                .permanent_at(slot)
                .expect("an object just moved onto the battlefield");
            arrive(s, t, permanent, entry)?;
            if from == Zone::Nowhere && entry.attach.is_some() {
                crate::actions::attach::stop_being_a_creature(s, t, permanent)?;
            }
            // See CR 702.37c: "When the spell resolves, it enters the battlefield with the
            // same characteristics the spell had." Its controller still pays its morph cost.
            if let Some(memos) = down {
                memos.remember(s, slot)?;
            }
            origin::remember(s, t, slot, from, cast_from, cast)?;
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
        crate::zones::command::parted(s, sink, parts.as_slice(), place)?;
    }
    for arranged in arranged.into_iter().flatten() {
        topped::settle(s, sink, arranged)?;
    }
    if !shufflers.is_empty() {
        shuffled::shuffle(s, t, sink, shufflers)?;
    }
    if !sink.chosen.is_empty() {
        remember_chosen(s, sink)?;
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
    if !arrived.is_empty() && left::counts_entered(t) {
        left::note_entered(s, t, arrived.as_slice())?;
        // The count may turn on an "as long as", which the triggers matched below read.
        if s.is_derived_stale() {
            refresh_before_triggers(s, t, sink)?;
        }
    }
    if !piles.is_empty() {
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
    if !arrived.is_empty() && t.can(Capability::BatchedEntries) {
        let entered = (moves.iter()).filter(|each| each.2 == Zone::Battlefield);
        trigger::match_batched_entering(s, t, &entered.map(|each| (each.0, each.1)))?;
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
    Ok(())
}
