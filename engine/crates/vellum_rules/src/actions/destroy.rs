//! Destroy ([CR 701.8](https://yawgatog.com/resources/magic-rules/#R7018)).
//!
//! Implements: CR 701.8, CR 702.12b

use vellum_card::{Keywords, Objects, Regeneration, Span, Types};
use vellum_kernel::Number as _;
use vellum_kernel::reference::{Permanent, Permanents};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement;
use crate::replacement::event::{self, Entry, Reason};
use crate::state::{Count, State, Zone};
use crate::table::Capability;

/// Destroys a permanent ([CR 701.8a](https://yawgatog.com/resources/magic-rules/#R7018a)):
/// "To destroy a permanent, move it from the battlefield to its owner's graveyard." One that
/// has left the battlefield since is not destroyed (see CR 400.7), nor is one with indestructible
/// ([`indestructible`]). A regeneration shield on it replaces the destruction
/// ([`replacement::destruction`]).
#[inline]
pub fn destroy<L: Layout>(game: &mut Game<'_, L>, permanent: Permanent<L>) -> Result<(), Full> {
    let Some(permanent) = game.state().permanent(permanent.into()) else {
        return Ok(());
    };
    let one = game
        .state()
        .permanents_in(Bitboard::single(permanent.slot()));
    destroy_all(game, one, Regeneration::Allowed)
}

/// Destroys a set of permanents simultaneously (CR 701.8a), as "Destroy each creature"
/// does: one event, so "whenever one or more" abilities see them together. Those with
/// indestructible stay ([`indestructible`]). Unless `regeneration` forbids it, a
/// regeneration shield replaces the destruction of the permanent it is on
/// ([`replacement::destruction`]).
#[inline]
pub fn destroy_all<L: Layout>(
    game: &mut Game<'_, L>,
    permanents: Permanents<L>,
    regeneration: Regeneration,
) -> Result<(), Full> {
    destroy_all_by(game, permanents, regeneration, None)
}

/// [`destroy_all`] by the spell or ability that the player `by` controls. The noncreature
/// permanents it destroys are counted for their controllers, in a game with a card that asks
/// ([`vellum_card::Tally::NoncreatureDestroyedByOpponent`]). Those are the ones still destroyed
/// after the replacement effects, wherever another effect then puts them. An Aura that umbra armor
/// destroys in place of one of `permanents` is not among them: the umbra armor destroyed it. A
/// game with no such card pays one load of the table. The moves name `by` as their cause
/// ([`event::Sink::moved_by`]).
#[inline]
fn destroy_all_by<L: Layout>(
    game: &mut Game<'_, L>,
    permanents: Permanents<L>,
    regeneration: Regeneration,
    by: Option<Seat>,
) -> Result<(), Full> {
    let permanents = permanents.slots();
    let count = Count::NoncreaturesDestroyedByOpponents;
    let tally_by = by.filter(|_| game.table.tally_place(count, Span::ThisTurn).is_some());
    // Read before a replacement effect can change what a permanent is.
    let noncreatures = tally_by.map(|by| (by, noncreatures(game.state(), permanents)));
    let permanents = game
        .state()
        .permanents_in(permanents & !indestructible(game.state(), permanents));
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let permanents = replacement::destruction(s, t, sink, permanents, regeneration, true)?;
    if let Some(by) = by
        && game.table.can(Capability::DestroyedByOpponent)
    {
        crate::stack::trigger::destroyed::match_destroyed_by_opponent(
            game.state, game.table, permanents, by,
        )?;
    }
    if game.table.can(Capability::WatchesDestruction) {
        crate::stack::trigger::destroyed::match_destroyed(game.state, game.table, permanents)?;
    }
    if let Some((by, noncreatures)) = noncreatures {
        note_destroyed(game, permanents & noncreatures, by)?;
    }
    let (to, reason) = (Zone::Graveyard, Reason::Destroy);
    let entry = Entry::default();
    let before = std::mem::replace(&mut game.sink.moved_by, by);
    let moved = event::move_batch(
        game.state, game.table, game.sink, permanents, to, reason, entry,
    );
    game.sink.moved_by = before;
    moved
}

/// Those of `permanents` with indestructible ([CR 702.12b]): "A permanent with indestructible
/// can't be destroyed." A regeneration shield on one is not used, since nothing would destroy
/// it.
///
/// [CR 702.12b]: https://yawgatog.com/resources/magic-rules/#R70212b
#[inline]
fn indestructible<L: Layout>(s: &State<L>, permanents: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    permanents.filter(|slot| s.derived(slot).keywords.contains(Keywords::INDESTRUCTIBLE))
}

/// Those of `permanents` that aren't creatures: an artifact creature is one.
#[cold]
#[inline(never)]
fn noncreatures<L: Layout>(s: &State<L>, permanents: Bitboard<L::Slot>) -> Bitboard<L::Slot> {
    permanents.filter(|slot| !s.derived(slot).types.contains(Types::CREATURE))
}

/// Counts each of `destroyed`, noncreature permanents about to leave the battlefield, for its
/// controller if `by`, who controls the spell or ability that destroys it, is their opponent. Each
/// token of a stack is a permanent of its own.
#[cold]
#[inline(never)]
fn note_destroyed<L: Layout>(
    game: &mut Game<'_, L>,
    destroyed: Bitboard<L::Slot>,
    by: Seat,
) -> Result<(), Full> {
    let s = &mut *game.state;
    for player in s.opponents_of(by).in_seat_order() {
        let theirs = destroyed.filter(|slot| s.controller(slot) == player);
        if theirs.is_empty() {
            continue;
        }
        let tokens = s.each_token(theirs).count();
        let n = L::Count::try_from_u64(tokens).ok_or(Full::here())?;
        let count = Count::NoncreaturesDestroyedByOpponents;
        s.count_by(game.table, count, player, n)?;
    }
    Ok(())
}

/// [`Effect::Destroy`](vellum_card::Effect::Destroy): "Destroy [objects]." A regeneration
/// shield saves a permanent unless `regeneration` is
/// [`Regeneration::Forbidden`] ([`destroy_all`]). The outcome is the permanents that left the
/// battlefield, which a regenerated one has not.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    regeneration: Regeneration,
) -> Result<Outcome<L>, Full> {
    let permanents = run.permanents(objects);
    destroy_these(run, permanents, regeneration)
}

/// [`instruction`] of permanents an instruction has already settled on.
pub(crate) fn destroy_these<L: Layout>(
    run: &mut Run<'_, '_, L>,
    permanents: Permanents<L>,
    regeneration: Regeneration,
) -> Result<Outcome<L>, Full> {
    if permanents.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    run.remember(permanents.slots())?;
    let found = run.with_piles(permanents.slots());
    let reads_destroyed = run.game().table.can(Capability::ReadsDestroyed);
    let mut pre_move = Vec::new();
    if reads_destroyed {
        let game = run.game();
        for slot in game
            .state
            .in_game_order(game.table, permanents.slots())?
            .iter()
            .copied()
        {
            let object = game.state.object_ref(slot);
            if let Some(permanent) = game.state.permanent(object) {
                game.state.record_last_known(game.table, permanent)?;
                pre_move.push((object, crate::combat::damage::tokens_of(game.state, object)));
            }
        }
    }
    let you = run.you();
    let before = run.tokens_in(found);
    destroy_all_by(run.game(), permanents, regeneration, Some(you))?;
    // A permanent that stayed still supplies its current information (see CR 608.2h):
    // "the effect uses the current information of that object if it's in the public
    // zone it was expected to be in". Both Run::remember and the destruction record
    // can have saved a snapshot before a replacement effect kept it on the battlefield.
    let s = &mut *run.game().state;
    if !s.last_known_rows().is_empty() {
        let stayed = s.permanents_in(permanents.slots()).slots();
        if !stayed.is_empty() {
            s.forget_current_sources(stayed);
        }
    }
    if reads_destroyed {
        run.keep_destroyed(found, &pre_move);
    }
    Ok(run.left_the_battlefield(found, before))
}
