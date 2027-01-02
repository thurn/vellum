//! Saga chapters, lore progression and the final sacrifice.
//!
//! Implements: CR 702.155, CR 715.2b, CR 715.2c, CR 715.2d, CR 715.3a, CR 715.3b, CR 715.3c, CR 715.4

use crate::bitboard::Bitboard;
use crate::card::{FaceAbility, FaceIx, Keywords, ObjectAbility, Prompt, Purpose, Subtype, Types};
use crate::continuous::{layers, rule_change};
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::query::Copiable;
use crate::replacement;
use crate::replacement::event::{CounterAction, Entry, Event, Sink};
use crate::stack::trigger;
use crate::state::{
    AbilityMask, AbilityRef, CounterKind, ObjectRef, PendingTrigger, State, Tracker, TriggerInfo,
    TriggeredAbility,
};
use crate::table::{Capability, GameTable};
use crate::zones::counters::{Putter, Together, listened};
use vellum_kernel::reference::Permanent;
use vellum_kernel::stacks::TriggerBatch as _;

type Chapter<L> = (<L as Layout>::Card, FaceIx, TriggeredAbility, (u8, u8));

/// The chapter abilities currently on a permanent, including abilities supplied by the layers.
#[allow(
    clippy::disallowed_methods,
    reason = "reads a granted chapter ability by the face it was given from"
)]
fn chapters<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    slot: L::Slot,
) -> impl Iterator<Item = Chapter<L>> + 'a {
    let (card, face) = s.definition(slot).record(t);
    let ordinary = s.abilities(t, slot).filter_map(move |(source, ability)| {
        let numbers = ability.chapter_numbers()?;
        let (card, face, index) = match source {
            ObjectAbility::Own(index) => (card, face, FaceAbility::Own(index)),
            ObjectAbility::Merged(..) => {
                let (card, face, index, _) = s.merged_ability(t, slot, source)?;
                (card, face, FaceAbility::Own(index))
            }
            ObjectAbility::Granted(index) => {
                let grant = s.granted_ability(slot, index)?;
                let (face, index) = grant.printed(t);
                (grant.card, face, FaceAbility::Grant(index))
            }
            ObjectAbility::Lent(..) | ObjectAbility::CardGrant(_) => return None,
        };
        Some((card, face, TriggeredAbility::of(index), numbers))
    });
    let exceptions = (t.can(Capability::GivesTriggers) && !s.lost_beyond_mana(slot))
        .then(|| s.text_values(slot))
        .into_iter()
        .flat_map(|values| values.given_abilities(t))
        .filter_map(move |(card, face, index)| {
            let index = FaceAbility::Grant(index);
            let numbers = t.def(card).face(face).ability(index).chapter_numbers()?;
            Some((card, face, TriggeredAbility::of(index), numbers))
        });
    ordinary.chain(exceptions)
}

/// Matches every chapter crossed by one lore placement, once per crossed number. A range
/// shares one body in the definition but represents a separate trigger for each number.
///
/// ([CR 715.2b]): “‘{rN}—[Effect]’ means ‘When one or more lore counters are put onto this Saga,
/// if the number of lore counters on it was less than N and became at least N, [effect].’”
///
/// ([CR 715.2c]): “‘{rN1}, {rN2}—[Effect]’ means the same as ‘{rN1}—[Effect]’ and
/// ‘{rN2}—[Effect].’”
///
/// A Saga with read ahead crosses more chapters than trigger on the turn it enters
/// ([CR 702.155a]): “Chapter abilities of this Saga can’t trigger the turn it entered the
/// battlefield unless it has exactly the number of lore counters on it specified in the chapter
/// symbol of that ability.”
///
/// [CR 702.155a]: https://yawgatog.com/resources/magic-rules/#R702155a
/// [CR 715.2b]: https://yawgatog.com/resources/magic-rules/#R7152b
/// [CR 715.2c]: https://yawgatog.com/resources/magic-rules/#R7152c
#[cold]
#[inline(never)]
pub(crate) fn match_lore<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
    before: L::Count,
) -> Result<(), Full> {
    use vellum_kernel::UnsignedNumber as _;
    let after = s.counters_of(slot, CounterKind::Lore);
    if before >= after {
        return Ok(());
    }
    let only_exact = t.can(Capability::ReadAhead)
        && s.derived(slot).keywords.contains(Keywords::READ_AHEAD)
        && s.tracked(Tracker::EnteredThisTurn, slot);
    let source = Some(s.object_ref(slot));
    let controller = s.controller(slot);
    // see CR 603.2c: each Saga of a stack of tokens has chapter abilities of its own.
    let tokens = s.multiplicity(slot);
    let batch = L::Batch::of(tokens, tokens > 1).unwrap_or_default();
    let mut matching: L::Queue<Chapter<L>, 64> = Default::default();
    for chapter @ (_, _, _, (first, last)) in chapters(s, t, slot) {
        if before < L::Count::from(last) && after >= L::Count::from(first) {
            matching.push(chapter)?;
        }
    }
    let before_u32 = before.to_u32_saturating();
    let after_u32 = after.to_u32_saturating();
    for &(card, face, ability, (first, last)) in matching.as_slice() {
        // A matching chapter has a last printed number higher than the old lore count.
        for number in u32::from(first).max(before_u32 + 1)..=u32::from(last).min(after_u32) {
            if only_exact && number != after_u32 {
                continue;
            }
            let number = u8::try_from(number).expect("the final chapter is a u8");
            let info = TriggerInfo::new(source, controller, L::Count::from(number));
            let of = AbilityRef {
                source,
                card,
                face,
                ability,
                controller: controller.into(),
            };
            trigger::enqueue(
                s,
                t,
                PendingTrigger {
                    of,
                    info,
                    words: None,
                    batch,
                },
            )?;
        }
    }
    Ok(())
}

/// Places the lore counters a Saga enters with (see CR 715.3a): one, the number chosen for
/// read ahead (see CR 715.3b), or as many as the replacement effects of counters made of
/// either as it entered
/// (`replacement::settle_entering_counters`).
#[cold]
#[inline(never)]
pub(crate) fn place_entry_lore<L: Layout>(
    s: &mut State<L>,
    permanent: Permanent<L>,
    amount: L::Count,
) -> Result<(), Full> {
    let object = s.current(ObjectRef::from(permanent)).expect("just arrived");
    let _ = s.add_counters(object, CounterKind::Lore, amount, false)?;
    Ok(())
}

/// Matches chapters from the lore permanents enter with (see [CR 122.6]):
/// "an object that's given counters as it enters the battlefield."
///
/// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
#[cold]
pub(crate) fn match_arrivals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    arrived: &[L::Slot],
) -> Result<(), Full> {
    for &slot in arrived {
        use vellum_kernel::Number as _;
        // See CR 122.6a: "If the effect doesn’t specify a player, the object’s controller puts
        // those counters on it."
        if t.can(Capability::LorePutBy) && !s.counters_of(slot, CounterKind::Lore).is_zero() {
            s.note_lore_put(slot, s.controller(slot))?;
        }
        match_lore(s, t, slot, L::Count::ZERO)?;
    }
    Ok(())
}

/// Adds lore to the active player's Sagas as one event. Match the triggers after all of
/// the counters are present, so every chapter sees the same battlefield.
///
/// ([CR 715.3c]): “As a player’s precombat main phase begins, that player puts a lore counter
/// on each Saga they control with one or more chapter abilities. This turn-based action
/// doesn’t use the stack.”
///
/// [CR 715.3c]: https://yawgatog.com/resources/magic-rules/#R7153c
#[cold]
#[inline(never)]
pub fn advance<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    active: Seat,
) -> Result<(), Full> {
    let saga = t.subtypes().has(Subtype::Saga);
    let mut adding = Bitboard::<L::Slot>::EMPTY;
    for (slot, derived) in s.permanents_with_derived() {
        if derived.controller == active
            && derived.types.contains(Types::ENCHANTMENT)
            && saga.of(derived.subtypes)
            && chapters(s, t, slot).next().is_some()
            && !rule_change::permanent_cant_get_counters(s, t, slot, CounterKind::Lore)
        {
            adding.insert(slot);
        }
    }
    if adding.is_empty() {
        return Ok(());
    }
    let ordered = s.in_game_order(t, adding)?;
    // The lore each Saga had before, which the chapters it crosses are matched from.
    // The lore each Saga is given beside it.
    let mut befores = L::Queue::<Option<(L::Count, L::Count)>, 128>::default();
    sink.together();
    // The counters are put on every Saga at once, so what each is given is settled before any
    // is placed. Placing one can leave the layers stale, and a Saga's controller and the
    // replacements of its counters are read from them.
    for &slot in ordered.as_slice() {
        // The turn-based action puts the counter, not an effect ([CR 715.3c]), so a
        // replacement of only the counters an effect puts does not apply, and any other does.
        // The Saga's controller puts it.
        let by = s.controller(slot);
        let amount = replacement::counters(
            s,
            t,
            sink,
            replacement::Counters {
                on: slot,
                kind: CounterKind::Lore,
                amount: L::Count::from(1),
                by_effect: false,
                by,
                modular: false,
            },
        )?;
        befores.push(Some((s.counters_of(slot, CounterKind::Lore), amount)))?;
    }
    for (&slot, &(_, amount)) in
        (ordered.as_slice().iter()).zip(befores.as_slice().iter().flatten())
    {
        let object = s
            .current(s.object_ref(slot))
            .expect("Saga on the battlefield");
        let layered = s.layers_read_counters(t, slot, CounterKind::Lore);
        sink.push(s.add_counters(object, CounterKind::Lore, amount, layered)?);
        if t.can(Capability::LorePutBy) && amount != L::Count::default() {
            s.note_lore_put(slot, active)?;
        }
    }
    layers::refresh(s, t, sink)?;
    for (&slot, &before) in ordered.as_slice().iter().zip(befores.as_slice()) {
        use vellum_kernel::Number as _;
        let before = before.map_or(L::Count::ZERO, |(before, _)| before);
        match_lore(s, t, slot, before)?;
    }
    if listened(t) {
        let placed = (ordered.as_slice().iter().copied()).zip(
            befores
                .as_slice()
                .iter()
                .flatten()
                .map(|&(_, amount)| amount),
        );
        lore_put(s, t, active, placed)?;
    }
    sink.apart();
    Ok(())
}

/// Matches the lore counters `active` put on their Sagas at once against the abilities that
/// listen for counters put, which a chapter ability is not. Out of line: only a game with such an
/// ability comes here.
#[cold]
#[inline(never)]
fn lore_put<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    active: Seat,
    placed: impl Iterator<Item = (L::Slot, L::Count)>,
) -> Result<(), Full> {
    use vellum_kernel::Number as _;
    let mut together = Together::new(Putter::other(active));
    for (slot, amount) in placed.filter(|(_, amount)| !amount.is_zero()) {
        let e = Event::CountersAdded {
            object: s.object_ref(slot),
            kind: CounterKind::Lore,
            amount,
            action: CounterAction::Plain,
            by: Some(active),
        };
        together.matched(s, t, &e)?;
    }
    together.finish(s, t)
}

/// The final chapter number of the Saga permanent in this slot, if it has chapter abilities.
///
/// ([CR 715.2d]): “A Saga’s final chapter number is the greatest value among chapter abilities
/// it has. If a Saga somehow has no chapter abilities, its final chapter number is 0.”
///
/// [CR 715.2d]: https://yawgatog.com/resources/magic-rules/#R7152d
pub fn saga_chapters<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u8> {
    if !t.subtypes().has(Subtype::Saga).of(s.derived(slot).subtypes) {
        return None;
    }
    final_chapter(s, t, slot)
}

fn final_chapter<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u8> {
    chapters(s, t, slot).map(|(_, _, _, (_, last))| last).max()
}

/// Whether `slot` has at least as many lore counters as its final chapter number, assuming it has
/// at least one chapter ability (see [CR 715.2d] and [CR 715.4]).
///
/// [CR 715.2d]: https://yawgatog.com/resources/magic-rules/#R7152d
/// [CR 715.4]: https://yawgatog.com/resources/magic-rules/#R7154
pub(crate) fn reached_final_chapter<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    // Chapters are listed from the first, so a Saga that has more to tell mostly says so
    // before all its abilities are read.
    let lore = s.counters_of(slot, CounterKind::Lore);
    let mut last_chapters = chapters(s, t, slot).map(|(.., (_, last))| last).peekable();
    last_chapters.peek().is_some() && last_chapters.all(|chapter| lore >= L::Count::from(chapter))
}

/// The `sagas` that must be sacrificed in the current state-based action batch. The last chapter
/// is read from current abilities. Waiting and stacked triggers are read from the definitions
/// recorded when they triggered, so a change in characteristics cannot erase them.
///
/// ([CR 715.2d]): “A Saga’s final chapter number is the greatest value among chapter abilities
/// it has. If a Saga somehow has no chapter abilities, its final chapter number is 0.”
///
/// ([CR 715.4]): “If the number of lore counters on a Saga permanent with one or more chapter
/// abilities is greater than or equal to its final chapter number, and it isn’t the source
/// of a chapter ability that has triggered but not yet left the stack, that Saga’s controller
/// sacrifices it. This state-based action doesn’t use the stack.”
///
/// [CR 715.2d]: https://yawgatog.com/resources/magic-rules/#R7152d
/// [CR 715.4]: https://yawgatog.com/resources/magic-rules/#R7154
#[cold]
#[inline(never)]
pub(crate) fn completed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sagas: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    sagas.filter(|slot| {
        if !reached_final_chapter(s, t, slot) {
            return false;
        }
        let source = Some(s.object_ref(slot));
        let chapter = |of: &AbilityRef<L, TriggeredAbility>| {
            of.source == source && trigger::ability(t, of).chapter_numbers().is_some()
        };
        !trigger::waiting_or_on_stack(s, chapter)
            && !crate::continuous::rule_change::cant_be_sacrificed(s, t, slot)
    })
}

/// The intrinsic entry replacements of a Saga (see [CR 614.12] for checking the
/// characteristics it would have on the battlefield).
///
/// Finding those characteristics plays the entry on a copy of the state, which an object
/// that cannot be a Saga is spared: one whose entering face does not print the subtype, in
/// a game where no card gives it otherwise ([`crate::table::GameTable::subtypes`]'s
/// `given`). A game with a Saga then copies the state only for a permanent that may be one.
///
/// ([CR 715.3a]): "Each Saga without read ahead has the intrinsic ability ‘This Saga enters with
/// a lore counter on it.’ This ability creates a replacement effect (see rule 614.1c)."
///
/// One with read ahead has the player who will control it, `controller`, choose the number
/// ([CR 715.3b]): "Each Saga with read ahead has the intrinsic abilities ‘As this Saga enters,
/// choose a number between one and this Saga’s final chapter number’ and ‘This Saga enters with
/// the chosen number of lore counters on it.’"
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
/// [CR 715.3a]: https://yawgatog.com/resources/magic-rules/#R7153a
/// [CR 715.3b]: https://yawgatog.com/resources/magic-rules/#R7153b
#[cold]
pub(crate) fn entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, controller): (L::Slot, Seat),
    entry: &mut Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<(), Full> {
    entry.saga_lore = match would_be_saga(s, t, slot, *entry, copied)? {
        None => return Ok(()),
        Some(EntryLore::One) => L::Count::from(1),
        Some(EntryLore::ReadAhead(last)) => {
            match chapter_question(s, t, (slot, controller), *entry, copied, last)? {
                None => L::Count::from(last),
                Some(d) => {
                    let answer = replacement::answer(s, sink, &d)?;
                    let Some(Opt::Number(number)) = d.candidates.option(answer) else {
                        unreachable!("every option is a chapter number");
                    };
                    number
                }
            }
        }
    };
    Ok(())
}

/// The lore counters a Saga enters with.
enum EntryLore {
    /// One (see CR 715.3a).
    One,
    /// The number chosen for read ahead, from one to this final chapter number (see CR 715.3b).
    ReadAhead(u8),
}

/// Whether the object in `slot` would be a Saga with its abilities on the battlefield, entering
/// as `entry` says and as a copy of `copied` if it is to be one (see CR 614.12), and if it would
/// have read ahead, its final chapter number.
///
/// None if it would be no such Saga.
fn would_be_saga<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<EntryLore>, Full> {
    let saga = t.subtypes().has(Subtype::Saga);
    if !saga.possible()
        || !(saga.of(t.subtypes().given()) || prints_saga(s, t, slot, &entry, copied))
    {
        return Ok(None);
    }
    let (permanent, last) = layers::entered(s, t, slot, entry, copied, |copy| {
        let permanent = *copy.derived(slot);
        let reads_ahead =
            t.can(Capability::ReadAhead) && permanent.keywords.contains(Keywords::READ_AHEAD);
        // “If a Saga somehow has no chapter abilities, its final chapter number is 0.”
        // (CR 715.2d)
        let last = reads_ahead.then(|| final_chapter(copy, t, slot).unwrap_or(0));
        (permanent, last)
    })?;
    let enters_with_lore = saga.of(permanent.subtypes) && !{ permanent.lost }.beyond_mana();
    Ok(enters_with_lore.then(|| last.map_or(EntryLore::One, EntryLore::ReadAhead)))
}

/// The question of which chapter the land `player` is playing from `slot` starts on, if it would
/// be a Saga with read ahead ([CR 715.3b]). It is asked before the land moves, as what it chooses
/// as it enters is ([`crate::state::Pending::EnterChoosing`]), and its entering ([`entering`])
/// asks the same question of the recorded answer. Out of line: only a game with read ahead
/// comes here.
///
/// [CR 715.3b]: https://yawgatog.com/resources/magic-rules/#R7153b
#[cold]
#[inline(never)]
pub(crate) fn played_land_chapter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (slot, player): (L::Slot, Seat),
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<Decision<L>>, Full> {
    match would_be_saga(s, t, slot, entry, copied)? {
        Some(EntryLore::ReadAhead(last)) => {
            chapter_question(s, t, (slot, player), entry, copied, last)
        }
        Some(EntryLore::One) | None => Ok(None),
    }
}

/// The question of the number `player` chooses for read ahead as the Saga in `slot` enters, from
/// one to its final chapter number `last` ([`Purpose::ReadAhead`]). It is about the object whose
/// face says the chapters ([`replacement::shown_with_face`]). None for a Saga with one chapter,
/// which leaves nothing to choose, and for one with no chapters, which enters with no lore
/// counters.
#[cold]
#[inline(never)]
fn chapter_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    (slot, player): (L::Slot, Seat),
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
    last: u8,
) -> Result<Option<Decision<L>>, Full> {
    if last < 2 {
        return Ok(None);
    }
    let values = replacement::entering_values(s, t, slot, entry, copied);
    let shown = replacement::shown_with_face(s, t, slot, values.record(t));
    let mut options: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for number in 1..=last {
        options.push(Opt::Number(L::Count::from(number)))?;
    }
    let prompt = Prompt::new(Purpose::ReadAhead);
    let d = Decision::options(player, DecisionKind::Mode, options, prompt);
    Ok(Some(d.about(Bitboard::single(shown))))
}

/// Whether the face the object in `slot` enters with, or the one it copies, prints the Saga
/// subtype.
#[inline]
fn prints_saga<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: &Entry<L>,
    copied: Option<Copiable<L>>,
) -> bool {
    let (card, face) = replacement::entering_values(s, t, slot, *entry, copied).record(t);
    t.subtypes()
        .has(Subtype::Saga)
        .of(t.face_subtypes(card, face))
}
