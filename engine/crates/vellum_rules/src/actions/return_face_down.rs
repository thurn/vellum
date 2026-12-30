//! Returning cards to the battlefield face down, neither manifested nor cloaked.
//!
//! Implements: none. Puts cards onto the battlefield face down as the manifest module does.

use vellum_card::{FaceDownWay, Objects, Players, Subtype};

use super::manifest;
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop};
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Entry, Reason};
use crate::state::{Memo, Zone};

/// [`vellum_card::FaceDownEffect::ReturnFaceDown`]: "return [cards] to the battlefield face down
/// under their owners' control" (see [CR 708.3]): "Objects that are put onto the battlefield face
/// down are turned face down before they enter the battlefield". The permanent has the face
/// [`FaceIx::DOWN`], which has no ward, and remembers that an effect turned it face down
/// ([`Memo::TurnedFaceDown`]): it was not manifested, so it can't be turned face up for its mana
/// cost. A card that a rule keeps off the battlefield stays where it
/// is. Every player saw the card in its public zone, so each still knows it. The outcome is the
/// permanents returned.
///
/// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
) -> Result<Outcome<L>, Stop> {
    under_owners(run, objects, FaceIx::DOWN)
}

/// [`vellum_card::FaceDownEffect::ReturnFaceDownLand`]: "return [cards] to the battlefield face
/// down under their owners' control. They're [subtype] lands" (see [CR 708.2a], see [CR 708.3]):
/// each enters with the face-down basic land face for `subtype` instead of the default 2/2, and
/// remembers [`Memo::TurnedFaceDown`].
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
/// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
pub(crate) fn as_land<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    subtype: Subtype,
) -> Result<Outcome<L>, Stop> {
    let face = FaceIx::down_land(subtype).expect("basic land subtype for ReturnFaceDownLand");
    under_owners(run, objects, face)
}

/// Returns each of `objects` that is not already on the battlefield to it under its owner's
/// control with face `face`.
fn under_owners<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    face: FaceIx,
) -> Result<Outcome<L>, Stop> {
    let cards = run.elsewhere_than(objects, Zone::Battlefield);
    let taker = run.taker();
    let game = run.game();
    let mut returned = Bitboard::EMPTY;
    for owner in game.state.players().in_seat_order() {
        let s = &*game.state;
        // A card in a shared graveyard has no owner until someone takes it.
        let theirs = cards.filter(|slot| s.object(slot).owner().unwrap_or(taker) == owner);
        returned |= enter(game, theirs, taker, owner, face, false)?;
    }
    settle(run, returned)
}

/// [`vellum_card::FaceDownEffect::ReturnFaceDownUnder`]: "return [cards] to the battlefield face
/// down under your control". Each enters as [`instruction`] says, under the control of the one
/// player named (see CR 110.2a) and not of its owner: whoever controlled a creature as it died
/// controls the ability that triggered (see CR 603.3a), so they get the permanent even when the
/// card went to another player's graveyard.
pub(crate) fn under<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    controller: Players,
) -> Result<Outcome<L>, Stop> {
    under_one(run, objects, controller, FaceIx::DOWN, false)
}

/// [`vellum_card::FaceDownEffect::ReturnFaceDownTappedAs`]: as [`under`], but each enters tapped
/// with the face `way` names (see [CR 708.2a]). It is never on the battlefield face up or
/// untapped, so nothing sees it enter as its printed card or become tapped (see [CR 708.3]).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
/// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
pub(crate) fn under_tapped<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    controller: Players,
    way: FaceDownWay,
) -> Result<Outcome<L>, Stop> {
    under_one(run, objects, controller, way.face(), true)
}

/// Puts `objects`, cards off the battlefield, onto it untapped under the control of the player
/// whose ability it is, with the face `way` names (see [CR 708.2a]).
///
/// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
pub(crate) fn under_you<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    way: FaceDownWay,
) -> Result<Outcome<L>, Stop> {
    under_one(run, objects, Players::You, way.face(), false)
}

/// Returns each of `objects` that is not already on the battlefield to it under the control of
/// the one player `controller` names, with face `face`.
fn under_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    controller: Players,
    face: FaceIx,
    tapped: bool,
) -> Result<Outcome<L>, Stop> {
    let Some(controller) = run.scene().players(controller).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let cards = run.elsewhere_than(objects, Zone::Battlefield);
    let taker = run.taker();
    let returned = enter(run.game(), cards, taker, controller, face, tapped)?;
    settle(run, returned)
}

/// Puts those of `cards` that no rule keeps off the battlefield onto it face down with `face`,
/// all at once, under `controller`'s control, as `taker` carries the instruction out. Returns the
/// permanents that are there face down.
fn enter<L: Layout>(
    game: &mut Game<'_, L>,
    cards: Bitboard<L::Slot>,
    taker: Seat,
    controller: Seat,
    face: FaceIx,
    tapped: bool,
) -> Result<Bitboard<L::Slot>, Stop> {
    let cards = manifest::allowed(game, cards, controller, face)?;
    if cards.is_empty() {
        return Ok(Bitboard::EMPTY);
    }
    let entry = Entry {
        controller: Some(controller),
        face,
        tapped,
        ..Entry::default()
    };
    event::move_batch_by(
        game.state,
        game.table,
        game.sink,
        taker,
        cards,
        Zone::Battlefield,
        Reason::Effect,
        entry,
    )?;
    Ok(cards.filter(|slot| {
        let object = game.state.object(slot);
        object.zone() == Zone::Battlefield && object.face().is_face_down()
    }))
}

/// Has each permanent `returned` remember that an effect turned it face down, and names them as
/// the outcome.
fn settle<L: Layout>(
    run: &mut Run<'_, '_, L>,
    returned: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let game = run.game();
    for &slot in game.state.in_game_order(game.table, returned)?.iter() {
        game.state.remember(slot, Memo::TurnedFaceDown)?;
    }
    Ok(run.now_in(returned, Zone::Battlefield))
}
