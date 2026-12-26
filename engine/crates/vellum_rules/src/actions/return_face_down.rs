//! Returning cards to the battlefield face down, neither manifested nor cloaked.
//!
//! Implements: none. Puts cards onto the battlefield face down as the manifest module does.

use vellum_card::Objects;

use super::manifest;
use crate::bitboard::Bitboard;
use crate::card::{FaceIx, Stop};
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{self, Entry, Reason};
use crate::state::{Memo, Zone};

/// [`vellum_card::KeywordEffect::ReturnFaceDown`]: "return [cards] to the battlefield face down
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
    let cards = run.elsewhere_than(objects, Zone::Battlefield);
    let taker = run.taker();
    let game = run.game();
    let mut returned = Bitboard::EMPTY;
    for owner in game.state.players().in_seat_order() {
        let s = &*game.state;
        // A card in a shared graveyard has no owner until someone takes it.
        let theirs = cards.filter(|slot| s.object(slot).owner().unwrap_or(taker) == owner);
        let theirs = manifest::allowed(game, theirs, owner, FaceIx::DOWN)?;
        if theirs.is_empty() {
            continue;
        }
        let entry = Entry {
            controller: Some(owner),
            face: FaceIx::DOWN,
            ..Entry::default()
        };
        event::move_batch_by(
            game.state,
            game.table,
            game.sink,
            taker,
            theirs,
            Zone::Battlefield,
            Reason::Effect,
            entry,
        )?;
        returned |= theirs.filter(|slot| {
            let object = game.state.object(slot);
            object.zone() == Zone::Battlefield && object.face().is_face_down()
        });
    }
    for &slot in game.state.in_game_order(game.table, returned)?.iter() {
        game.state.remember(slot, Memo::TurnedFaceDown)?;
    }
    Ok(run.now_in(returned, Zone::Battlefield))
}
