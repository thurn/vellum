//! Turning a face-down permanent face up: what happens as it turns, whoever has it turn and
//! however that is paid for, and the ways it is turned with nothing paid. An effect turns it up
//! ([`turn_up_instruction`]), or a replacement effect does as it would be used ([`before_use`]).
//!
//! Implements: CR 701.40g, CR 708.8, CR 708.11

use vellum_card::{Objects, Replaced, Rewrite, Span};
use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::{CardDef, Stop};
use crate::continuous::layers;
use crate::continuous::rule_change::cant_turn_face_up;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{self, Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement;
use crate::replacement::event::{self, Event, Sink};
use crate::state::{Count, State, Zone};
use crate::table::{Capability, GameTable};
use crate::zones::{self, counters::Putter};

/// Turns the face-down `permanent` face up, as `by` does with the special action or an effect
/// they control. It is the same permanent ([CR 708.8]): "Any abilities relating to the
/// permanent entering the battlefield don't trigger and don't have any effect, because the
/// permanent has already entered the battlefield." So only what it does as it is turned face up,
/// and then what triggers on that, happens.
///
/// Every way of turning a permanent on the battlefield face up comes here.
///
/// [CR 708.8]: https://yawgatog.com/resources/magic-rules/#R7088
pub(super) fn turned_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    by: Seat,
) -> Result<(), Full> {
    s.turn_face_up(t, permanent);
    note_face_down_play(s, t, by)?;
    layers::refresh(s, t, sink)?;
    crate::game::designations::check_permanents(s, t, sink)?;
    if t.can(Capability::ActsAsTurnedUp) {
        act_as_turned_up(s, t, sink, permanent)?;
    }
    let turned = Event::TurnedFaceUp {
        object: permanent.into(),
        by,
    };
    event::settle(s, t, sink, turned)
}

/// Has the permanent, which has just turned face up, do what its own abilities say it does as it is
/// turned face up ([CR 708.11]): "If a face-down permanent would have an 'As [this permanent] is
/// turned face up . . .' ability after it's turned face up, that ability is applied while that
/// permanent is being turned face up, not afterward." The abilities are those it has now, so one
/// that lost them all does nothing. Each puts counters on it, and all of them are counted before
/// any is put.
///
/// Out of line: only a game with a card that says so comes here.
///
/// [CR 708.11]: https://yawgatog.com/resources/magic-rules/#R70811
#[cold]
#[inline(never)]
fn act_as_turned_up<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let slot = permanent.slot();
    let controller = s.controller(slot);
    let abilities: Vec<_> =
        replacement::statics(s, t, slot, |_, r| match (r.replaces, r.rewrite) {
            (Replaced::ThisTurnedFaceUp, Rewrite::EntersWithCounters(kind, &n)) => Some((kind, n)),
            _ => None,
        })
        .collect();
    let mut counters = Vec::with_capacity(abilities.len());
    for (_, ability, (kind, amount)) in abilities {
        crate::coverage::hit(ability);
        let n = interpret::amount_for(s, t, slot, controller, amount)?;
        counters.push((kind, L::Count::try_from_u64(n.into()).ok_or(Full::here())?));
    }
    for (kind, n) in counters {
        let mut game = Game::new(s, t, sink);
        zones::counters::add(&mut game, permanent, kind, n, Putter::effect(controller))?;
    }
    layers::refresh(s, t, sink)
}

/// Notes for the turn that a permanent entered face down under `player`'s control or that
/// `player` turned one face up ([`Count::FaceDownPlays`]), once however often either happens.
/// Nothing, in a game with no card that asks.
pub(crate) fn note_face_down_play<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<(), Full> {
    let noted = s.counted(t, Count::FaceDownPlays, Span::ThisTurn, player);
    if noted.is_zero() {
        s.count(t, Count::FaceDownPlays, player)?;
    }
    Ok(())
}

/// Whether an effect that turns the permanent in `slot` face up would do so: it is face down, a
/// card that isn't an instant or sorcery card represents it (see CR 701.40g), and nothing says
/// that it can't be turned face up.
pub(crate) fn can_turn_up<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.object(slot).face().is_face_down()
        && !cant_turn_face_up(s, t, slot)
        && s.represented_def(t, slot)
            .is_some_and(|card| !is_instant_or_sorcery(card))
}

/// Whether the front face of `card`, which a face-down permanent turns up with, is an instant or
/// a sorcery.
#[allow(
    clippy::disallowed_methods,
    reason = "a face-down card turns face up with its front face"
)]
fn is_instant_or_sorcery(card: &CardDef) -> bool {
    card.front().is_instant_or_sorcery()
}

/// Whether the object in `slot` is face down and an instant or sorcery card is what lies there. A
/// card exiled face down has no types to read, and still can't enter the battlefield (see
/// CR 400.4a).
#[inline]
pub(crate) fn hides_instant_or_sorcery<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> bool {
    s.object(slot).face().is_face_down()
        && s.represented_def(t, slot)
            .is_some_and(is_instant_or_sorcery)
}

/// [`vellum_card::Effect::TurnFaceUp`]: "turn [permanents] face up", with nothing paid. A
/// face-down permanent represented by an instant or sorcery card is only revealed ([CR 701.40g]):
/// "If a manifested permanent that's represented by an instant or sorcery card would turn face up,
/// its controller reveals it and leaves it face down." A face-down card in exile is turned up
/// whatever card it is, as The Creation of Avacyn says ([`State::turn_face_up_in_exile`]). The
/// outcome is the objects turned up.
///
/// [CR 701.40g]: https://yawgatog.com/resources/magic-rules/#R70140g
pub(crate) fn turn_up_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    let named = run.scene().objects(objects);
    let by = run.you();
    let mut turned = Bitboard::EMPTY;
    let exiled = named & run.state().in_zone(Zone::Exile);
    for &slot in run.in_game_order(exiled)?.iter() {
        let game = run.game();
        if game.state.object(slot).face().is_face_down() {
            game.state.turn_face_up_in_exile(game.sink, by, slot);
            turned.insert(slot);
        }
    }
    if !turned.is_empty() {
        // A static ability may count the cards in exile, and the next instruction reads permanents.
        let game = run.game();
        layers::refresh(game.state, game.table, game.sink)?;
    }
    let named = run.permanents(objects).slots();
    for &slot in run.in_game_order(named)?.iter() {
        let (game, _) = run.resolving();
        let (s, t) = (&mut *game.state, game.table);
        let down = s.object(slot).face().is_face_down();
        if can_turn_up(s, t, slot) {
            let permanent = s.permanent_at(slot).expect("a permanent named");
            // No cost was paid, so no X was chosen for one.
            s.take_x(slot, L::Count::ZERO)?;
            turned_up(s, t, game.sink, permanent, by)?;
            turned.insert(slot);
        } else if down
            && !cant_turn_face_up(s, t, slot)
            && s.represented_def(t, slot)
                .is_some_and(is_instant_or_sorcery)
        {
            s.reveal(game.sink, s.controller(slot), slot);
        }
    }
    Ok(Outcome::acted_on(run.state(), turned))
}

/// Turns the face-down permanent in `slot` face up first if it would now be used and remembers
/// that it is turned face up then ([`crate::state::Memo::TurnsUpWhenUsed`]): Illusionary
/// Mask's "If the creature that spell becomes as it resolves has not been turned face up and
/// would assign or deal damage, be dealt damage, or become tapped, instead it's turned face up
/// and assigns or deals damage, is dealt damage, or becomes tapped." The event that would use
/// it then happens to the permanent face up. The rules call this as the permanent would
/// become tapped, assign combat damage, or deal or be dealt damage.
///
/// Turning it face up uses no stack and can't be responded to, as the card's ruling says of a
/// replacement effect (see [CR 614.1a]): "Effects that use the word 'instead' are replacement
/// effects." It applies before any other replacement or prevention of the same event, which
/// all still apply to the permanent face up. One AND in a game where nothing is cast face
/// down.
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
#[inline]
pub(crate) fn before_use<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if !t.can(Capability::Morph) {
        return Ok(());
    }
    turn_up_if_used(s, t, sink, slot)
}

#[cold]
#[inline(never)]
fn turn_up_if_used<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    if !s.object(slot).face().is_face_down()
        || !s.turns_up_when_used(slot)
        || cant_turn_face_up(s, t, slot)
    {
        return Ok(());
    }
    let Some(permanent) = s.permanent_at(slot) else {
        return Ok(());
    };
    let controller = s.controller(slot);
    s.take_x(slot, L::Count::ZERO)?;
    turned_up(s, t, sink, permanent, controller)
}
