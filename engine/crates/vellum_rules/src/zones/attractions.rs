//! Opening Attractions, the replacement that sends one to its owner's junkyard, and the visits a
//! roll makes (see [CR 718]).
//!
//! The kernel keeps which cards have an Astrotorium back and where each is
//! ([`vellum_kernel::attractions`]). A game with an Attraction deck is never dealt in
//! [`crate::layout::Small`]. In a game without one, only a card that says to roll to visit
//! Attractions reaches a function here, and its roll visits nothing.
//!
//! Implements: CR 505.5, CR 701.51, CR 701.52, CR 702.159, CR 718.6
//!
//! [CR 718]: https://yawgatog.com/resources/magic-rules/#R718

use vellum_card::{Effect, FaceIx, Players, Span, Subtype};
use vellum_kernel::Number as _;

use crate::actions::dice;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::objects::phasing;
use crate::replacement::event::{Event, EventKind, MatchedEvent, Sink};
use crate::stack::trigger;
use crate::state::{Count, ObjectRef, State, Zone};
use crate::table::{Capability, GameTable};

/// Each of `players`, in turn order, opens `count` Attractions, one after another ([CR 701.51b]):
/// "To open an Attraction, move the top card of your Attraction deck off the Attraction deck, turn
/// it face up, and put it onto the battlefield under your control." A player whose deck is empty,
/// or who plays without one, opens nothing ([CR 701.51a]): "A player may open an Attraction only
/// during a game in which that player is playing with an Attraction deck". The outcome is those
/// that entered.
///
/// [CR 701.51a]: https://yawgatog.com/resources/magic-rules/#R70151a
/// [CR 701.51b]: https://yawgatog.com/resources/magic-rules/#R70151b
pub(crate) fn open_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: u8,
) -> Result<Outcome<L>, Full> {
    if !run.game().table.has_attractions() {
        return Ok(Outcome::NOTHING);
    }
    let mut opened = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        for _ in 0..count {
            opened |= open(run.game(), player)?;
        }
    }
    Ok(run.now_in(opened, Zone::Battlefield))
}

/// `player` opens the top card of their Attraction deck, if there is one, and it is returned if it
/// entered. An ability that triggers on it asks for no less ([CR 701.51c]): "If an effect prevents
/// that Attraction from entering the battlefield or replaces entering the battlefield with another
/// event, that ability doesn’t trigger."
///
/// [CR 701.51c]: https://yawgatog.com/resources/magic-rules/#R70151c
fn open<L: Layout>(game: &mut Game<'_, L>, player: Seat) -> Result<Bitboard<L::Slot>, Full> {
    let Some(&top) = game.state.attraction_deck(player).first() else {
        return Ok(Bitboard::EMPTY);
    };
    let card = game.state.object_ref(top);
    super::put_onto_battlefield(game, card, player, FaceIx::FRONT, None)?;
    if !game.state.object(top).on_battlefield() {
        return Ok(Bitboard::EMPTY);
    }
    let (s, t) = (&mut *game.state, game.table);
    if t.listens_anywhere().hears(EventKind::Acted) {
        let object = s.object_ref(top);
        trigger::match_built(s, t, &MatchedEvent::OpenedAttraction { object, player })?;
    }
    Ok(Bitboard::single(top))
}

/// The Attractions `player` controls, in the order they entered the battlefield.
fn controlled<'a, L: Layout>(
    s: &'a State<L>,
    t: &'a GameTable,
    player: Seat,
) -> impl Iterator<Item = L::Slot> + 'a {
    (s.battlefield().iter().copied())
        .filter(move |&slot| s.controller(slot) == player)
        .filter(move |&slot| s.has_subtype(t, slot, Subtype::Attraction))
}

/// The roll of the active `player` as their precombat main phase begins, once their Sagas have their
/// lore counters ([CR 505.5]): "if the active player controls one or more Attractions and it’s the
/// active player’s precombat main phase, the active player rolls to visit their Attractions. ... This
/// turn-based action doesn’t use the stack." Out of line: only a game with an Attraction deck comes
/// here.
///
/// [CR 505.5]: https://yawgatog.com/resources/magic-rules/#R5055
#[cold]
#[inline(never)]
pub(crate) fn visit_as_main_phase_begins<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    if controlled(s, t, player).next().is_some() {
        // A lore counter put on just before is an event of its own.
        s.end_event();
        roll_to_visit(&mut Game::new(s, t, sink), player, None)?;
        s.end_event();
    }
    Ok(())
}

/// [`vellum_card::ChoiceEffect::RollToVisit`]: each of `players`, in turn order, rolls to visit their
/// Attractions, also one who controls none. The outcome is the last result.
#[cold]
#[inline(never)]
pub(crate) fn visit_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let source = run.resolution().source();
    let mut outcome = Outcome::NOTHING;
    for player in run.in_turn_order(players) {
        let result = roll_to_visit(run.game(), player, source)?;
        run.keep_die_result(result);
        let result = u32::try_from(result.max(0)).unwrap_or(u32::MAX);
        outcome = Outcome::of(Bitboard::EMPTY, result)?;
    }
    Ok(outcome)
}

/// `player` rolls to visit their Attractions ([CR 701.52a]): "To roll to visit your Attractions, roll
/// a six-sided die." What replaces, rerolls or modifies a roll has been applied to the result
/// before any Attraction is compared with it, and it is returned. `source` is the object whose
/// ability says to roll, if one does.
///
/// [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a
fn roll_to_visit<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    source: Option<ObjectRef<L>>,
) -> Result<i64, Full> {
    let result = dice::roll_six_sided(game, player, source)?;
    let (s, t) = (&mut *game.state, game.table);
    if t.listens_anywhere().hears(EventKind::Acted) || !s.delayed().is_empty() {
        let result = L::Count::try_from_i64(result.max(0)).ok_or_else(Full::here)?;
        trigger::match_built(s, t, &MatchedEvent::VisitRoll { player, result })?;
    }
    let (s, t) = (&mut *game.state, game.table);
    if t.can(Capability::PhasesOutUntilRoll) {
        phasing::ended_by_visit_roll(s, t, game.sink, (player, result))?;
    }
    // No number past the faces of the die is ever lit up.
    visit(game, player, u8::try_from(result).unwrap_or(0))?;
    Ok(result)
}

/// The visits of `player`, who rolled `result` to visit their Attractions ([CR 701.52a]): "if you
/// control one or more Attractions with a number lit up that is equal to that result, each of those
/// Attractions has been “visited” and its visit ability triggers." The Attractions are all found,
/// and counted among those the player visited this turn, before any ability triggers. Returns them.
///
/// The caller makes the roll.
///
/// [CR 701.52a]: https://yawgatog.com/resources/magic-rules/#R70152a
pub fn visit<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    result: u8,
) -> Result<Vec<ObjectRef<L>>, Full> {
    let (s, t) = (&mut *game.state, game.table);
    layers::refresh(s, t, game.sink)?;
    let visited: Vec<ObjectRef<L>> = controlled(s, t, player)
        .filter(|&slot| s.attraction_lights(t, slot).has(result))
        .map(|slot| s.object_ref(slot))
        .collect();
    if game.sink.records() {
        // For the cue on all the Attractions visited at once, which nothing in the rules reads.
        game.sink.together();
        for &object in &visited {
            game.sink.note(Event::PermanentAffected {
                object,
                controller: player,
                source_controller: player,
                impact: None,
            });
        }
        game.sink.apart();
    }
    if t.tally_place(Count::AttractionsVisited, Span::ThisTurn)
        .is_some()
    {
        for &object in &visited {
            if s.note_visited(player, object)? {
                let count =
                    L::Count::try_from_u64(s.multiplicity(object.slot)).ok_or(Full::here())?;
                s.count_by(t, Count::AttractionsVisited, player, count)?;
            }
        }
        // A static ability may read the count.
        layers::rederive(s, t)?;
    }
    if t.listens_anywhere().hears(EventKind::Acted) || !s.delayed().is_empty() {
        for &object in &visited {
            let event = MatchedEvent::Visited {
                object,
                player,
                result,
            };
            trigger::match_built(s, t, &event)?;
        }
    }
    Ok(visited)
}

/// [`vellum_card::ChoiceEffect::ClaimPrize`] ([CR 702.159b]): "This text is part of its visit ability.
/// To claim the prize of an Attraction, perform the actions listed after the long dash." So `prize` is
/// carried out in this resolution, and the prize has been claimed once all of it was followed, whatever
/// it came to. The Attraction is the ability's source, which its prize may have sacrificed.
///
/// [CR 702.159b]: https://yawgatog.com/resources/magic-rules/#R702159b
#[cold]
#[inline(never)]
pub(crate) fn claim_prize<L: Layout>(
    run: &mut Run<'_, '_, L>,
    prize: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let object = run.resolution().source();
    let player = run.resolution().entry.controller();
    run.game().sink.note(Event::PrizeClaimed { player });
    let outcome = run.carry_out_sequence_after(Outcome::NOTHING, std::slice::from_ref(prize))?;
    let game = run.game();
    let (s, t) = (&mut *game.state, game.table);
    if let Some(object) = object
        && t.listens_anywhere().hears(EventKind::Acted)
    {
        trigger::match_built(s, t, &MatchedEvent::ClaimedPrize { object, player })?;
    }
    Ok(outcome)
}

/// Whether a card with an Astrotorium back may not go to `to` ([CR 718.6]): "If a card with an
/// Astrotorium card back would be put into a zone other than the battlefield, exile, or the command
/// zone from anywhere, instead its owner puts it into the command zone." A card that leaves the game
/// with its owner is put into no zone.
///
/// [CR 718.6]: https://yawgatog.com/resources/magic-rules/#R7186
fn turned_away(to: Zone) -> bool {
    matches!(
        to,
        Zone::Library | Zone::Hand | Zone::Graveyard | Zone::Stack
    )
}

/// Whether that replacement sends the object in `slot` to the command zone instead of `to`. It
/// competes with the other replacements of the move (see CR 616.1). A merged permanent goes there
/// whole if one of its cards has such a back (see [CR 731.3d]): "applying one of those replacement
/// effects to the object applies it to all components of the object." False without a test in a
/// layout that keeps no command zone.
///
/// [CR 731.3d]: https://yawgatog.com/resources/magic-rules/#R7313d
#[inline]
pub(crate) fn replaces<L: Layout>(s: &State<L>, slot: L::Slot, to: Zone) -> bool {
    State::<L>::KEEPS_COMMAND_ZONE
        && turned_away(to)
        && s.has_attraction_cards()
        && std::iter::once(slot)
            .chain(s.pile(slot))
            .any(|card| s.is_attraction_card(card))
}
