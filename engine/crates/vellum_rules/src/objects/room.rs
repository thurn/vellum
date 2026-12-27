//! Rooms ([CR 709.5]): which door an entering Room has unlocked, the special action that unlocks
//! a locked one, the effects that unlock or lock one, and the event of a door becoming unlocked.
//!
//! The face up of a Room says which of its doors are unlocked
//! ([`vellum_card::definition::Shape::Room`]), so a locked half's name, mana cost and rules text
//! are not there for anything that reads the permanent. One function, [`change`], gives a Room
//! on the battlefield an unlocked designation or takes one from it, whatever tells it to.
//!
//! Implements: CR 116.2m, CR 709.5
//!
//! [CR 709.5]: https://yawgatog.com/resources/magic-rules/#R7095

use vellum_card::definition::Shape;
use vellum_card::{ActionSet, Door, FaceIx, Objects, Prompt, Purpose};
use vellum_kernel::event::DoorChange;
use vellum_kernel::reference::Permanent;

use crate::bitboard::Bitboard;
use crate::card::ManaCost;
use crate::card::Stop;
use crate::casting::color_for_life::{self, special};
use crate::continuous::rule_change::as_paid;
use crate::decision::{Decision, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue};
use crate::mana::{self, Paying};
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::{self, Event, Sink};
use crate::stack::trigger;
use crate::state::{ColorForLife, Pending, State, Zone};
use crate::table::{Capability, GameTable};

/// The face that the Room in `slot` enters the battlefield with, `up` as the move says it
/// ([CR 709.5d]): "A permanent with a shared type line is given the “left half unlocked”
/// designation as it enters the battlefield if its left half was cast as a spell. It is given the
/// “right half unlocked” designation as it enters the battlefield if its right half was a cast as
/// a spell. If it’s entering the battlefield and neither half was cast as a spell, it enters with
/// neither unlocked designation." A spell that resolves has the face of the half cast, and so has
/// a copy of one. One AND in a game with no Room.
///
/// [CR 709.5d]: https://yawgatog.com/resources/magic-rules/#R7095d
#[inline]
pub(crate) fn entering<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    up: FaceIx,
) -> FaceIx {
    if t.can(Capability::Rooms)
        && !up.is_face_down()
        && s.object(slot).zone() != Zone::Stack
        && s.copiable(slot).shape(t) == Shape::Room
    {
        FaceIx::LOCKED
    } else {
        up
    }
}

/// Matches the doors that the permanents of `arrived` entered with unlocked against the abilities
/// that listen for one ([CR 709.5h]): "These abilities trigger when that permanent is given the
/// appropriate unlocked designation, regardless of whether it was given that designation while
/// entering the battlefield or after entering the battlefield." Its controller unlocked it.
///
/// [CR 709.5h]: https://yawgatog.com/resources/magic-rules/#R7095h
#[cold]
#[inline(never)]
pub(crate) fn match_arrivals<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    arrived: &[L::Slot],
) -> Result<(), Full> {
    for &slot in arrived {
        let Some(up) = s.room_face(t, slot) else {
            continue;
        };
        for door in Door::BOTH.into_iter().filter(|door| door.is_unlocked(up)) {
            let unlocked = Event::DoorChanged {
                object: s.object_ref(slot),
                player: s.controller(slot),
                door,
                change: DoorChange::Unlocked,
            };
            trigger::match_event(s, t, &unlocked)?;
        }
    }
    Ok(())
}

/// Unlocks the door `door` of `permanent` for `player`, and has the abilities that listen for it
/// trigger ([CR 709.5f]): "To unlock half of a permanent, a player chooses a locked half of that
/// permanent, and that permanent is given the appropriate unlocked designation." With `unlock`
/// false it locks the door instead ([CR 709.5g]): "To lock half of a permanent, a player chooses
/// an unlocked half of that permanent, and that permanent loses the appropriate unlocked
/// designation." No ability triggers on that. Nothing happens to a permanent with no such door.
///
/// [CR 709.5f]: https://yawgatog.com/resources/magic-rules/#R7095f
/// [CR 709.5g]: https://yawgatog.com/resources/magic-rules/#R7095g
pub(crate) fn change<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    door: Door,
    unlock: bool,
    player: Seat,
) -> Result<(), Full> {
    match s.change_door(t, permanent, door, unlock, player) {
        Some(changed) => event::settle(s, t, sink, changed),
        None => Ok(()),
    }
}

/// What [`vellum_card::Effect::Doors`] lets its player do: unlock each locked door of the Rooms
/// among `rooms`, and with [`vellum_card::DoorChange::LockOrUnlock`] lock each unlocked one. The
/// Rooms come in the order the game keeps, the left door of each first.
pub(crate) fn doors<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rooms: Objects,
    how: vellum_card::DoorChange,
) -> Result<Vec<Opt<L>>, Full> {
    let named = run.in_game_order(run.permanents(rooms).slots())?;
    let game = run.game();
    let mut out = Vec::new();
    for &slot in named.iter() {
        let Some(up) = game.state.room_face(game.table, slot) else {
            continue;
        };
        for door in Door::BOTH {
            if !door.is_unlocked(up) {
                out.push(Opt::Unlock { slot, door });
            } else if how == vellum_card::DoorChange::LockOrUnlock {
                out.push(Opt::Lock { slot, door });
            }
        }
    }
    Ok(out)
}

/// [`vellum_card::Effect::Doors`]: "unlock a locked door of [Room]" or "lock or unlock a door of
/// [Room]". The controller of the spell or ability chooses the door as it resolves (see
/// CR 608.2d), whoever controls the Room, and pays nothing. With no such door nothing happens.
/// The outcome is the Room whose door changed.
///
/// Out of line: only a game with a card that says so comes here.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    rooms: Objects,
    how: vellum_card::DoorChange,
) -> Result<Outcome<L>, Stop> {
    let offered = doors(run, rooms, how)?;
    if offered.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let about = (offered.iter())
        .filter_map(|&option| option.object_named(run.state()))
        .fold(Bitboard::EMPTY, |about, slot| {
            about | Bitboard::single(slot)
        });
    let you = run.you();
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::Door);
    let answer = choices::door(game, resolution, you, offered, prompt, about)?;
    let (Opt::Unlock { slot, door } | Opt::Lock { slot, door }) = answer else {
        unreachable!("a door is answered with one of the doors, not {answer:?}");
    };
    let unlock = matches!(answer, Opt::Unlock { .. });
    let permanent = game.state.permanent_at(slot).expect("a Room offered");
    let (s, t) = (&mut *game.state, game.table);
    change(s, t, game.sink, permanent, door, unlock, you)?;
    Ok(Outcome::acted_on(run.state(), Bitboard::single(slot)))
}

/// The unlock cost of the door `door` of the Room in `slot` ([CR 709.5e]): "A player who controls
/// a permanent that has one or more locked halves may pay the mana cost of a locked half of that
/// permanent to give that permanent the appropriate unlocked designation. This cost is referred
/// to as an “unlock cost.”" None for an unlocked door, or for a permanent that is no Room.
///
/// [CR 709.5e]: https://yawgatog.com/resources/magic-rules/#R7095e
#[allow(
    clippy::disallowed_methods,
    reason = "a locked half is no face the permanent has up"
)]
fn unlock_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    door: Door,
) -> Option<ManaCost> {
    let up = s.room_face(t, slot)?;
    let half = s.copiable(slot).turned(t, door.face()).face(t);
    (!door.is_unlocked(up) && half.has_mana_cost).then(|| {
        let printed = half.cost.with_x(0);
        crate::continuous::unlock_cost::changed(s, t, s.controller(slot), printed)
    })
}

/// Appends the special actions that unlock a door of a Room `player` controls, for those they
/// can pay for ([CR 116.2m]): "A player can take this action any time they have priority and the
/// stack is empty during a main phase of their turn." One AND in a game with no Room.
///
/// [CR 116.2m]: https://yawgatog.com/resources/magic-rules/#R1162m
#[inline]
pub(crate) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.can(Capability::Rooms) {
        locked_doors(s, t, player, out)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn locked_doors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if !crate::casting::sorcery_timing(s, player) {
        return Ok(());
    }
    for &slot in s.battlefield() {
        if s.controller(slot) != player {
            continue;
        }
        for door in Door::BOTH {
            if let Some(cost) = unlock_cost(s, t, slot, door)
                && color_for_life::payable_so(s, t, player, cost, 0, |cost, life| {
                    payable(s, t, player, cost, life)
                })?
            {
                out.push(Opt::Unlock { slot, door })?;
            }
        }
    }
    Ok(())
}

/// The unlock payment uses the same plans as turning a permanent face up. Neither
/// action asks which objects to tap or sacrifice for mana. Before unlocking the
/// door, "a player may activate an activated mana ability whenever they have
/// priority" (see [CR 605.3a]).
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    life: u16,
) -> Result<bool, Full> {
    let paying = Paying::taking(t, ActionSet::UNLOCK_DOOR).owing(life);
    let cost = as_paid(s, t, player, cost)?;
    mana::payable_without_outlets(s, t, player, cost, Bitboard::EMPTY, paying)
}

/// The least life `player` must pay for symbols of a color to unlock `door` of the Room in `slot`.
pub(crate) fn least_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    door: Door,
) -> Result<u8, Full> {
    let Some(cost) = unlock_cost(s, t, slot, door) else {
        return Ok(0);
    };
    let paying = ColorForLife::Unlocking {
        player,
        slot,
        door,
        cost,
    };
    special::least_life(s, t, player, paying)
}

/// Takes the special action: pays the unlock cost by the one payment plan there is, or asks how,
/// then unlocks the door.
///
/// See [CR 116.3](https://yawgatog.com/resources/magic-rules/#R1163): "If a player takes a special
/// action, that player receives priority afterward."
pub(crate) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    door: Door,
) -> Result<(), Full> {
    s.give_priority(player);
    let cost = unlock_cost(s, t, slot, door).expect("a locked door offered to unlock");
    let paying = ColorForLife::Unlocking {
        player,
        slot,
        door,
        cost,
    };
    let Some(paid) = special::before(s, t, paying)? else {
        return Ok(());
    };
    pay_rest(s, t, sink, player, slot, door, paid.left_of(cost))
}

/// Pays `cost`, what is left of the unlock cost once some of its symbols may have been paid with
/// life, and unlocks the door.
pub(crate) fn pay_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    door: Door,
    cost: ManaCost,
) -> Result<(), Full> {
    if cost.is_zero() {
        return finish(s, t, sink, player, slot, door);
    }
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let mut as_paid = cost;
        let paying = Paying::taking(t, ActionSet::UNLOCK_DOOR);
        let plans = face_down::plans(s, t, sink, player, &mut as_paid, greedy, paying)?;
        debug_assert!(!plans.is_empty(), "the action is offered only when payable");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            face_down::pay_plan(s, t, sink, player, as_paid, plan, paying)?;
            return finish(s, t, sink, player, slot, door);
        }
    }
    s.ask(Pending::UnlockingDoor {
        player,
        slot,
        door,
        remaining: cost,
    });
    Ok(())
}

/// The question of paying what is left of an unlock cost, `remaining`.
#[cold]
#[inline(never)]
pub(crate) fn payment_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    remaining: ManaCost,
) -> Result<Decision<L>, Full> {
    face_down::special_action_payment(
        s,
        t,
        sink,
        player,
        remaining,
        Paying::taking(t, ActionSet::UNLOCK_DOOR),
    )
}

/// Applies an answer to the question of paying an unlock cost, and unlocks the door once the
/// cost is paid.
#[allow(
    clippy::too_many_arguments,
    reason = "the question's four parts and the answer to it"
)]
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    door: Door,
    remaining: ManaCost,
    option: Opt<L>,
) -> Result<(), Full> {
    let paying = Paying::taking(t, ActionSet::UNLOCK_DOOR);
    let remaining = face_down::pay_mana(s, t, sink, player, remaining, option, paying)?;
    if remaining.is_zero() {
        s.settle_question();
        finish(s, t, sink, player, slot, door)
    } else {
        s.ask(Pending::UnlockingDoor {
            player,
            slot,
            door,
            remaining,
        });
        Ok(())
    }
}

/// Unlocks the door paid for. A mana ability that paid may have sacrificed the Room, which then
/// has no door to unlock.
fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    door: Door,
) -> Result<(), Full> {
    match s.permanent_at(slot) {
        Some(room) => change(s, t, sink, room, door, true, player),
        None => Ok(()),
    }
}

/// The door of the Room that lists the own ability at `index` of the face `up`: with both doors
/// unlocked, the abilities of the left half come before those of the right.
#[allow(
    clippy::disallowed_methods,
    reason = "counts the abilities printed on the left half"
)]
pub(crate) fn door_of(
    t: &GameTable,
    card: impl vellum_kernel::ids::CardId,
    up: FaceIx,
    index: usize,
) -> Option<Door> {
    match up {
        FaceIx::FRONT => Some(Door::Left),
        FaceIx::FUSED if index < t.def(card).front().abilities.len() => Some(Door::Left),
        FaceIx::BACK | FaceIx::FUSED => Some(Door::Right),
        _ => None,
    }
}
