//! Leaving a game that goes on without the player who left (see [CR 800.4]): "Unlike two-player
//! games, multiplayer games can continue after one or more players have left the game." A
//! player leaves as they lose or concede in such a game (`sba`). A game of two ends instead, and
//! never comes here.
//!
//! What else 800.4 asks of the rest of the engine is where it happens, and reads
//! [`State::has_departures`], which is always false in `Small`:
//!
//! - priority and decisions of a player who left go to the next player in turn order
//!   (`vellum_kernel`'s `State::give_priority` and `State::decider`; CR 800.4a, 800.4h, 800.4j);
//! - the next turn is the next player's still in the game (`State::next_player`; CR 800.4k);
//! - their triggered abilities are never put on the stack (`State::queue_trigger`; CR 800.4d);
//! - a spell they took goes back to the player they took it from (here; CR 800.4a);
//! - control changes and tokens for them, and combat damage to them, do not happen
//!   (`continuous::gain_control`, `zones::tokens`, `combat::damage`; CR 800.4b, 800.4e);
//! - a permanent left to a departed player as a control-changing effect ends at cleanup or as
//!   a turn begins is exiled (`turn`, through [`exile_orphans`]; CR 800.4c);
//! - a cost they would pay is not paid (`casting::payment`; CR 800.4f);
//! - a choice a resolving object asks of them is made by another player ([`chooser`], read by
//!   the interpreter's `Run::chooser`; CR 800.4g);
//! - a question that is open as they leave is settled, or stays open for another player
//!   (`question`; CR 800.4a, 800.4j).
//!
//! [CR 800.4]: https://yawgatog.com/resources/magic-rules/#R8004
//!
//! Implements: CR 800.4

use vellum_kernel::reference::Exile;

use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::casting;
use crate::continuous::layers;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{self, Entry, Event, LossCause, MatchedEvent, Reason, Sink};
use crate::stack::trigger;
use crate::state::{ObjectMarks, Pending, StackEntry, State, Zone, ZoneKey};
use crate::table::{Capability, GameTable};

mod question;

/// The zones of a player's own that hold the objects they own, besides the stack. The ante zone
/// is not among them ([CR 800.4n]): "When a player leaves the game, objects that player owns in
/// the ante zone do not leave the game."
///
/// [CR 800.4n]: https://yawgatog.com/resources/magic-rules/#R8004n
const OWNED: [Zone; 5] = [
    Zone::Library,
    Zone::Hand,
    Zone::Battlefield,
    Zone::Graveyard,
    Zone::Exile,
];

/// Who makes a choice that a resolving object controlled by `controller` asks of `departed`,
/// who has left the game (see [CR 800.4g]): "If an object requires a player who has left the
/// game to make a choice other than whether to pay a cost, the controller of the object chooses
/// another player to make that choice. If the original choice was to be made by an opponent of
/// the controller of the object, that player chooses another opponent if possible." A choice
/// whether to pay a cost is not made at all (CR 800.4f, `casting::payment`).
///
/// The engine has no question that asks a player to choose a player, so the controller's
/// choice is fixed. For a `departed` opponent it is the next opponent of the controller in turn
/// order after them, or the controller if no opponent is left. For a teammate it is the controller,
/// who would hand no choice of their own team to an opponent. A `departed` controller's objects left with them (CR
/// 800.4a), so that case falls back to the next player in turn order (CR 800.4h,
/// `State::decider`).
///
/// [CR 800.4g]: https://yawgatog.com/resources/magic-rules/#R8004g
#[cold]
#[inline(never)]
pub(crate) fn chooser<L: Layout>(s: &State<L>, controller: Seat, departed: Seat) -> Seat {
    if departed == controller || !s.players().contains(controller) {
        return s.decider(departed);
    }
    if !s.are_opponents(controller, departed) {
        return controller;
    }
    let opponents = s.opponents_of(controller);
    let mut player = departed;
    for _ in 0..Seat::ALL.len() {
        player = s.next_player(player);
        if opponents.contains(player) {
            return player;
        }
    }
    controller
}

/// Matches the loss of each of `leaving` against the abilities that trigger on a player losing,
/// before the first of them leaves. They lose as one happening (see
/// [CR 704.3](https://yawgatog.com/resources/magic-rules/#R7043): "performs all applicable
/// state-based actions simultaneously as a single event"), so a permanent that one of them owns
/// still sees the others lose.
///
/// Each loser is still in the game, so a permanent that remembers choosing one of them still names
/// them. A player who concedes loses too (see CR 104.3a).
#[cold]
#[inline(never)]
pub(crate) fn match_losses<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    leaving: PlayerSet,
) -> Result<(), Full> {
    // The game as it was before the spell being cast hears the losses too, in case it is undone.
    if let Some(mut game) = s.take_before_cast() {
        match_losses(&mut game, t, &mut Sink::default(), leaving)?;
        s.put_before_cast(game);
    }
    if !t.listens_anywhere().hears(event::EventKind::PlayerLost) && s.delayed().is_empty() {
        return Ok(());
    }
    // A player may concede while the layer results are stale, and the match reads who controls
    // each permanent.
    layers::refresh(s, t, sink)?;
    for player in s.players_in_turn_order(leaving) {
        trigger::match_built(s, t, &MatchedEvent::PlayerLost { player })?;
    }
    Ok(())
}

/// `player` leaves the game for `cause`, which goes on without them. They are one of `leaving`, who
/// all leave at once, one call for each, after [`match_losses`] has matched their losses.
///
/// As [CR 800.4a](https://yawgatog.com/resources/magic-rules/#R8004a) says: "When a player
/// leaves the game, all objects (see rule 109) owned by that player leave the game and any
/// effects which give that player control of any objects or players end. Then, if that player
/// controlled any objects on the stack not represented by cards, those objects cease to exist.
/// Then, if there are any objects still controlled by that player, those objects are exiled.
/// This is not a state-based action. It happens as soon as the player leaves the game. If the
/// player who left the game had priority at the time they left, priority passes to the next
/// player in turn order who's still in the game."
///
/// What leaves the game goes to [`Zone::Nowhere`]. A designation they hold passes on first
/// (`designations::pass_on`). The objects still under their control are read after the
/// effects giving them control end and the layers are applied again: an object they control
/// only by an effect returns to its controller as the effect ends (CR 800.4a's second example,
/// Act of Treason), and an object that entered under their control but that another player
/// controls by an effect stays, until that effect ends ([`exile_orphans`]).
#[cold]
#[inline(never)]
pub(crate) fn leave<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    leaving: PlayerSet,
    cause: LossCause<L>,
) -> Result<(), Full> {
    let before = question::Before::read(s, t, sink, player)?;
    // They leave the game as it was before the spell being cast too, in case it is undone.
    let mut undone = s.take_before_cast();
    if let Some(game) = &mut undone {
        leave(game, t, &mut Sink::default(), player, leaving, cause)?;
    }
    s.forget_pass_of(player);
    sink.push(Event::LeftGame { player, cause });
    crate::game::designations::pass_on(s, t, sink, leaving)?;
    s.record_player_lost(t, player);
    s.mark_left(player);
    // A team that takes its turns together goes on without them.
    s.pass_on_turns_of_departed(player);
    // CR 800.4d: "If a triggered ability that would be controlled by a player who has left the
    // game would be put onto the stack, it isn't put on the stack." That holds for those already
    // waiting and for delayed ones too.
    s.discard_triggers_of(player);
    // All objects owned by that player leave the game: their spells first, then the rest.
    let mut owned = Bitboard::EMPTY;
    for zone in OWNED {
        owned |= s.zone(ZoneKey::Of(player, zone));
    }
    if s.has_attraction_cards() {
        // The player's Attraction deck, and what was put into the command zone, no zone of `OWNED`.
        owned |= s.attraction_deck(player).into_iter().collect();
        owned |= s
            .command_zone()
            .filter(|slot| s.object(slot).owner() == Some(player) && !s.is_commander(slot));
    }
    owned |= unstack(s, t, sink, |s, slot| s.object(slot).owner() == Some(player))?;
    // An Aura enchanting them stays on the battlefield attached to nothing, until the next
    // state-based actions put it into its owner's graveyard, which may be after the open
    // question is answered. See [CR 704.5m]: "If an Aura is attached to an illegal object or
    // player, or is not attached to an object or player, that Aura is put into its owner's
    // graveyard."
    //
    // [CR 704.5m]: https://yawgatog.com/resources/magic-rules/#R7045m
    let enchanting: Vec<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.object(slot).enchanted_player() == Some(player))
        .collect();
    for slot in enchanting {
        if let Some(permanent) = s.permanent_at(slot) {
            s.unattach(permanent);
        }
    }
    // Their emblems have no event to report: nothing else can see an emblem leave.
    s.remove_emblems(player)?;
    // A phased-out permanent is in no battlefield list. See [CR 702.26k]: "Phased-out
    // permanents owned by a player who leaves the game also leave the game."
    //
    // [CR 702.26k]: https://yawgatog.com/resources/magic-rules/#R70226k
    let phased = (s.phased_out()).filter(|slot| s.object(slot).owner() == Some(player));
    // The return effect (see CR 610.3) cannot see such a source leave. See [CR 702.26b]:
    // "a phased-out permanent is treated as though it does not exist." End the wait
    // before the batch collects cards to return from exile.
    //
    // [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    for source in phased.one_per_stack().sorted(|slot| slot) {
        for slot in s.unstacked(s.exiled_until(source)).sorted(|slot| slot) {
            if let Some(card) = s.card_in(s.object_ref(slot), Exile) {
                s.end_exiled_until(card);
                s.unmark(
                    slot,
                    ObjectMarks::RETURNS_TO_HAND.union(ObjectMarks::RETURNS_TO_GRAVEYARD),
                );
            }
        }
    }
    owned |= phased;
    event::move_batch(
        s,
        t,
        sink,
        owned,
        Zone::Nowhere,
        Reason::Effect,
        Entry::default(),
    )?;
    if t.can(Capability::OffersSideboard) {
        s.withdraw_offered_of(player)?;
    }
    // Effects which give that player control of any objects or players end. A spell they took
    // goes back to the player they took it from, if that player is still in the game.
    s.end_effects_of_departed(t, player);
    return_taken_spells(s, player)?;
    layers::refresh(s, t, sink)?;
    // Objects on the stack that they control and that aren't cards cease to exist: their
    // abilities. A copy of a spell is theirs to own (see CR 707.10), so it has left already.
    while let Some(place) = s
        .stack()
        .iter()
        .rposition(|entry| entry.spell().is_none() && entry.controller() == player)
    {
        let mut game = crate::game::Game::new(s, t, sink);
        if !crate::actions::counter::counter_ability(&mut game, place)? {
            break;
        }
    }
    // The objects still controlled by them are exiled: spells they cast from another player's
    // cards, and permanents they control now that the layers are applied again. One that
    // entered under their control but that another player controls by an effect stays.
    let theirs = unstack(s, t, sink, |s, slot| s.controller(slot) == player)?;
    let permanents: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| s.controller(slot) == player)
        .collect();
    let exiled = theirs | permanents;
    event::move_batch(
        s,
        t,
        sink,
        exiled,
        Zone::Exile,
        Reason::Effect,
        Entry::default(),
    )?;
    layers::refresh(s, t, sink)?;
    pass_on_from(s, player);
    if let Some(game) = undone {
        s.put_before_cast(game);
    }
    question::settle(s, t, sink, &before)?;
    // The spell has left with them.
    if s.pending() == &Pending::None {
        s.forget_before_cast();
    }
    Ok(())
}

/// What `player`, who has left, passes on to those still in the game. If they had priority, the
/// next player in turn order gets it. Teammates who now sit next to each other see each other's
/// hands (see CR 811.5): "Teammates can't review each other's hands unless they are sitting next
/// to each other."
fn pass_on_from<L: Layout>(s: &mut State<L>, player: Seat) {
    s.open_hands();
    if s.turn().priority() == player {
        s.give_priority(player);
    }
}

/// Ends `player`'s control of each spell they took (see CR 800.4a): "any effects which give
/// that player control of any objects or players end". It goes to who controlled it before them,
/// or before that where they have left too. A spell with no such player stays theirs, and is
/// exiled with the other objects they control.
fn return_taken_spells<L: Layout>(s: &mut State<L>, player: Seat) -> Result<(), Full> {
    while let Some((spell, before)) = (s.stack().iter())
        .filter(|entry| entry.controller() == player)
        .filter_map(StackEntry::spell)
        .find_map(|spell| Some((s.spell(spell)?, s.spell_returns_to(spell.slot, player)?)))
    {
        s.take_spell(spell, before)?;
    }
    Ok(())
}

/// Exiles each permanent whose controller has left the game, once the layers are applied
/// again after effects ended. The rules call it where a control-changing effect can end with
/// players gone: as effects expire at cleanup and as a turn begins.
///
/// As [CR 800.4c] says: "If an effect that gives a player still in the game control of an
/// object ends, there is no other effect giving control of that object to another player in
/// the game, and the player who controlled that object by default has left the game, the
/// object is exiled. This is not a state-based action. It happens as soon as the
/// control-changing effect ends."
///
/// A permanent whose controller after the layers is a player who has left is one whose
/// default controller left: every effect giving a departed player control ended as they left
/// (`State::end_effects_of_departed`), and nothing gives one control again (CR 800.4b).
///
/// [CR 800.4c]: https://yawgatog.com/resources/magic-rules/#R8004c
#[cold]
#[inline(never)]
pub(crate) fn exile_orphans<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    layers::refresh(s, t, sink)?;
    let players = s.players();
    let orphans: Bitboard<L::Slot> = (s.battlefield().iter().copied())
        .filter(|&slot| !players.contains(s.controller(slot)))
        .collect();
    if orphans.is_empty() {
        return Ok(());
    }
    event::move_batch(
        s,
        t,
        sink,
        orphans,
        Zone::Exile,
        Reason::Effect,
        Entry::default(),
    )?;
    layers::refresh(s, t, sink)
}

/// Takes each spell on the stack that `of` accepts off it, for its card to be moved elsewhere,
/// and returns their slots.
fn unstack<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    of: impl Fn(&State<L>, L::Slot) -> bool,
) -> Result<Bitboard<L::Slot>, Full> {
    let mut taken = Bitboard::EMPTY;
    while let Some(spell) = (s.stack().iter())
        .filter_map(StackEntry::spell)
        .find(|spell| !taken.contains(spell.slot) && of(s, spell.slot))
    {
        taken.insert(spell.slot);
        if let Some(spell) = s.spell(spell) {
            casting::unstack(s, t, sink, spell, Zone::Nowhere)?;
        }
    }
    Ok(taken)
}
