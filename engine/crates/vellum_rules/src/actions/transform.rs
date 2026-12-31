//! Cards put onto the battlefield transformed
//! ([CR 712.11a](https://yawgatog.com/resources/magic-rules/#R71211a)).
//!
//! Implements: CR 701.27a, CR 701.27c, CR 701.27d, CR 701.27e, CR 701.27g, CR 701.28a, CR 712.11a, CR 712.11b

use vellum_card::definition::Shape;
use vellum_card::{Objects, Players, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop, Types};
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Entry, EntryLink, EventKind, Reason};
use crate::state::{CounterKind, ObjectRef, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones;
use vellum_kernel::reference::Permanent;

mod as_transforms;
pub(crate) use as_transforms::attach_turned;
pub(crate) mod attached;
mod barred;
pub(crate) use barred::cant_transform;
use barred::free_to_transform;

/// Turns a permanent to its other face ([CR 701.27a]): "To transform a permanent, turn
/// it over so that its other face is up." A single-faced card that copies a double-faced
/// card cannot transform ([CR 701.27d]): "If a spell or ability instructs a player to
/// transform a permanent that isn’t represented by a double-faced token or a double-faced
/// card, nothing happens." A double-faced card that copies a single-faced one can: it turns over,
/// and still shows what it copies. A modal double-faced card is one, so it transforms too. A
/// face-down permanent cannot transform (see CR 712.12a).
///
/// [CR 701.27a]: https://yawgatog.com/resources/magic-rules/#R70127a
/// [CR 701.27d]: https://yawgatog.com/resources/magic-rules/#R70127d
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face a permanent would transform into (see CR 701.27e)"
)]
fn turned_face<L: Layout>(s: &State<L>, t: &GameTable, permanent: Permanent<L>) -> Option<FaceIx> {
    let slot = permanent.slot();
    let printed = t.def(s.own_card(slot));
    let shown = s.object(slot).face();
    if !printed.shape.is_double_faced() || shown.is_face_down() {
        return None;
    }
    // A merged permanent under a single-faced card has no face of its own to turn to.
    let turns = s.side_under_copy(slot).is_some() || s.copiable(slot).shape(t).is_double_faced();
    if !turns {
        return None;
    }
    let face = match s.own_face(slot) {
        FaceIx::FRONT => FaceIx::BACK,
        FaceIx::BACK => FaceIx::FRONT,
        _ => return None,
    };
    // CR 701.27e: "If a spell or ability instructs a player to transform a permanent,
    // and the face that permanent would transform into is an instant or sorcery face,
    // nothing happens." https://yawgatog.com/resources/magic-rules/#R70127e
    (!printed
        .face(face)
        .types
        .intersects(Types::INSTANT.union(Types::SORCERY)))
    .then_some(face)
}

/// The face an instruction to transform turns `permanent` to, if it transforms
/// ([`turned_face`]). A permanent with daybound or nightbound transforms only by those
/// abilities (see [CR 702.145b]): daybound means "This permanent can't transform except due to
/// its daybound ability," and nightbound the same of itself (see CR 702.145e).
///
/// [CR 702.145b]: https://yawgatog.com/resources/magic-rules/#R702145b
fn other_face<L: Layout>(game: &Game<'_, L>, permanent: Permanent<L>) -> Option<FaceIx> {
    let (s, t) = (&*game.state, game.table);
    if t.can(Capability::DayNight) {
        let (card, face) = s.definition(permanent.slot()).record(t);
        let facts = t.facts(card, face);
        if facts.daybound() || facts.nightbound() {
            return None;
        }
    }
    turned_face(s, t, permanent)
}

/// Transform immediately during a replacement ([CR 701.27a](https://yawgatog.com/resources/magic-rules/#R70127a)): "turn it over so that
/// its other face is up." Report the turn itself, even if a copy effect still gives
/// the permanent the same characteristics afterwards.
pub(crate) fn during_replacement<L: Layout>(
    game: &mut Game<'_, L>,
    permanent: Permanent<L>,
) -> Result<bool, Full> {
    if cant_transform(game.state, game.table, permanent.slot()) {
        return Ok(false);
    }
    let Some(face) = other_face(game, permanent) else {
        return Ok(false);
    };
    game.state.transform_permanent(game.table, permanent, face);
    layers::refresh(game.state, game.table, game.sink)?;
    crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
    transformed(game.state, game.table, permanent.slot())?;
    Ok(true)
}

/// Transforms `permanent` by its daybound or nightbound ability (see CR 702.145c and see
/// CR 702.145f), if it can transform at all ([`turned_face`]). Whether it did. The caller
/// refreshes the layers and then raises the event ([`transformed`]).
pub(crate) fn bound_transform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    permanent: Permanent<L>,
) -> bool {
    let Some(face) = turned_face(s, t, permanent) else {
        return false;
    };
    s.transform_permanent(t, permanent, face);
    true
}

/// Matches the event of the permanent in `slot` having transformed against the triggered
/// abilities that listen for it: "whenever this creature transforms into", and "enters or
/// transforms into" (see CR 701.27a). Called after every transform, once the layers are
/// refreshed. A game none of whose cards listens for it builds no event, at the cost of one AND.
#[inline]
pub(crate) fn transformed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<(), Full> {
    if t.listens_anywhere().hears(EventKind::Transformed) {
        raise_transformed(s, t, slot)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn raise_transformed<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Result<(), Full> {
    let object = s.object_ref(slot);
    crate::stack::trigger::match_event(s, t, &event::Event::Transformed { object })
}

/// Carries out a transform and refreshes the layers before the next instruction reads
/// characteristics. The affected object stays the same (CR 701.27c). What each one's new face says
/// it does as it transforms comes before anything triggers on the transform
/// ([`as_transforms::apply`]).
///
/// Converting is this too ([CR 701.28a]): "Those rules apply to converting a permanent just as
/// they apply to transforming a permanent."
///
/// [CR 701.28a]: https://yawgatog.com/resources/magic-rules/#R70128a
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let objects = run.scene().objects(objects);
    turn_over(run, objects)
}

/// "If it's a double-faced card, you may transform it", of the permanents in `entered`: `player`
/// is asked once about those that would turn over, and not at all if none would (see CR 608.2d).
#[cold]
#[inline(never)]
pub(crate) fn may_turn<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    entered: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let (game, resolution) = run.resolving();
    let turning = free_to_transform(game.state, game.table, entered).filter(|slot| {
        (game.state.permanent_at(slot)).is_some_and(|it| other_face(game, it).is_some())
    });
    if turning.is_empty() {
        return Ok(());
    }
    let prompt = Prompt::new(Purpose::May);
    if choices::yes_no(game, resolution, player, prompt, turning)? {
        turn_over(run, turning)?;
    }
    Ok(())
}

/// Transforms `objects` at once ([`instruction`]).
fn turn_over<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let mut affected = Bitboard::EMPTY;
    // Read before the first of them turns over, because they all transform at once.
    let game = run.game();
    let objects = free_to_transform(game.state, game.table, objects);
    for &slot in run.in_game_order(objects)?.iter() {
        let (game, resolution) = run.resolving();
        let Some(permanent) = game.state.permanent_at(slot) else {
            continue;
        };
        let own_source = resolution.entry.source() == Some(permanent.into());
        // CR 701.27g: "In both cases, if the permanent has already transformed or
        // converted, an instruction to do either is ignored."
        // https://yawgatog.com/resources/magic-rules/#R70127g
        if own_source && resolution.entry.source_has_transformed() {
            continue;
        }
        if let Some(face) = other_face(game, permanent) {
            game.state.transform_permanent(game.table, permanent, face);
            if own_source {
                resolution.entry.mark_source_transformed();
            }
            affected.insert(slot);
        }
    }
    if !affected.is_empty() {
        let game = run.game();
        layers::refresh(game.state, game.table, game.sink)?;
        crate::game::designations::check_permanents(game.state, game.table, game.sink)?;
        if game.table.can(Capability::ActsAsTransforms) {
            for &slot in run.in_game_order(affected)?.iter() {
                as_transforms::apply(run, slot)?;
            }
        }
        let game = run.game();
        let mut transformed_ones = game.state.permanents_in(affected);
        while let Some(permanent) = game.state.next_permanent(&mut transformed_ones) {
            transformed(game.state, game.table, permanent.slot())?;
        }
    }
    Ok(Outcome::acted_on(run.state(), affected))
}

/// Those of `objects` that an instruction to transform them would turn over
/// ([`instruction`]), which "you may transform it" asks about.
pub(crate) fn transformable<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Bitboard<L::Slot> {
    let objects = run.permanents(objects).slots();
    let (game, resolution) = run.resolving();
    free_to_transform(game.state, game.table, objects).filter(|slot| {
        game.state.permanent_at(slot).is_some_and(|permanent| {
            let ignored = resolution.entry.source() == Some(permanent.into())
                && resolution.entry.source_has_transformed();
            !ignored && other_face(game, permanent).is_some()
        })
    })
}

/// Exiles a permanent, then returns it to the battlefield transformed under its owner's
/// control. It returns as a new object
/// (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)) with its back face up
/// ([`return_transformed`]). If it already left the battlefield, it isn't exiled, so it
/// doesn't return.
pub fn exile_and_return_transformed<L: Layout>(
    game: &mut Game<'_, L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let Some(permanent) = game.state.permanent(permanent.into()) else {
        return Ok(());
    };
    zones::move_to(game, permanent.into(), Zone::Exile, Reason::Exile)?;
    let slot = permanent.slot();
    if game.state.object(slot).zone() != Zone::Exile {
        return Ok(());
    }
    // Exile is never shared, so the exiled card has an owner.
    let Some(owner) = game.state.object(slot).owner() else {
        return Ok(());
    };
    return_transformed(game, owner, game.state.object_ref(slot))
}

/// Returns a card to the battlefield transformed under its owner's control
/// ([CR 712.11a](https://yawgatog.com/resources/magic-rules/#R71211a)): "If a spell or
/// ability puts a double-faced card onto the battlefield 'transformed' or 'converted,' it
/// enters the battlefield with its back face up. If a player is instructed to put a card
/// that isn't a double-faced card onto the battlefield transformed or converted, that card
/// stays in its current zone." It returns as a new object, and one that has changed zones
/// since it was named does not move
/// (see [CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)). A card in a shared
/// graveyard has no owner, and `player`, who performs the instruction, takes it.
pub fn return_transformed<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    card: ObjectRef<L>,
) -> Result<(), Full> {
    return_with_controller(game, player, card, Entry::default())
}

/// Returns a card to the battlefield under its owner's control, or `player`'s if it has none,
/// with a flip card's alternative characteristics. One that has changed zones since it was
/// named does not move. The caller gives a flip card its flipped status.
pub(super) fn return_flipped<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    card: ObjectRef<L>,
) -> Result<(), Full> {
    if !game.state.is_current(card) {
        return Ok(());
    }
    let flips = game.state.copiable(card.slot).shape(game.table) == Shape::Flip;
    let owner = game.state.object(card.slot).owner();
    let entry = Entry {
        controller: Some(owner.unwrap_or(player)),
        face: if flips { FaceIx::BACK } else { FaceIx::FRONT },
        ..Entry::default()
    };
    enter(game, card, entry)
}

/// Shares the transformed-entry checks between the owner and specified-controller
/// instructions. See [CR 110.2a]: "If an effect instructs a player to put an object onto the
/// battlefield, that object enters the battlefield under that player's control unless the
/// effect states otherwise."
///
/// [CR 110.2a]: https://yawgatog.com/resources/magic-rules/#R1102a
fn return_with_controller<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    card: ObjectRef<L>,
    how: Entry<L>,
) -> Result<(), Full> {
    let Some(entry) = turned_entry(game, player, card, how) else {
        return Ok(());
    };
    enter(game, card, entry)
}

/// How `card` enters the battlefield with its back face up, as the effect that puts it there says
/// in `how`, or `None` if it stays in its current zone: it has changed zones since it was named, it
/// isn't double-faced, or its back face is an instant or sorcery. It enters under its owner's
/// control if `how` names no controller, or `player`'s if it has no owner.
#[allow(
    clippy::disallowed_methods,
    reason = "reads the back face the card would enter with (see CR 712.11b)"
)]
fn turned_entry<L: Layout>(
    game: &Game<'_, L>,
    player: Seat,
    card: ObjectRef<L>,
    how: Entry<L>,
) -> Option<Entry<L>> {
    if !game.state.is_current(card) {
        return None;
    }
    let values = game.state.copiable(card.slot);
    if !values.shape(game.table).is_double_faced() {
        return None;
    }
    // CR 712.11b: "If a player is instructed to put a double-faced card onto the
    // battlefield with an instant or sorcery face up, that card stays in its current zone."
    // https://yawgatog.com/resources/magic-rules/#R71211b
    if values
        .turned(game.table, FaceIx::BACK)
        .face(game.table)
        .types
        .intersects(Types::INSTANT.union(Types::SORCERY))
    {
        return None;
    }
    let controller = (how.controller)
        .or_else(|| game.state.object(card.slot).owner())
        .unwrap_or(player);
    // See CR 702.167c: "An ability of a permanent may refer to the exiled cards used to craft
    // it." The materials stay exiled with the permanent the card returns as.
    Some(Entry {
        controller: Some(controller),
        face: FaceIx::BACK,
        link: (game.state.crafted_from(card.slot)).map_or(EntryLink::None, EntryLink::Exiled),
        ..how
    })
}

/// Puts `card` onto the battlefield as `entry`, which names its controller, says.
fn enter<L: Layout>(
    game: &mut Game<'_, L>,
    card: ObjectRef<L>,
    entry: Entry<L>,
) -> Result<(), Full> {
    let (slot, to) = (card.slot, Zone::Battlefield);
    let by = entry.controller.expect("a returned card has a controller");
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    event::move_batch_by(
        s,
        t,
        sink,
        by,
        Bitboard::single(slot),
        to,
        Reason::Effect,
        entry,
    )
}

/// Returns each card transformed (CR 712.11a) in the order the game lists them. The outcome
/// is the permanents that entered. An effect that names a controller must name one player.
/// Each enters tapped if `tapped`, and with `counters` on it, among the counters its own text or a
/// rule gives it
/// (see CR 614.12).
#[cold]
#[inline(never)]
pub(crate) fn return_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
    tapped: bool,
    controller: Option<Players>,
    counters: Option<(CounterKind, u8)>,
) -> Result<Outcome<L>, Full> {
    let controller = match controller {
        Some(players) => match run.scene().players(players).sole() {
            Some(player) => Some(player),
            None => return Ok(Outcome::NOTHING),
        },
        None => None,
    };
    let cards = run.elsewhere_than(cards, Zone::Battlefield);
    let taker = run.taker();
    for &slot in run.in_game_order(cards)?.iter() {
        let card = run.state().object_ref(slot);
        let how = Entry {
            tapped,
            controller,
            counters: counters.map(|(kind, n)| (kind, L::Count::from(n))),
            ..Entry::default()
        };
        return_with_controller(run.game(), taker, card, how)?;
    }
    Ok(run.now_in(cards, Zone::Battlefield))
}
