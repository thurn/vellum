//! Noting a card's name as it is put onto the battlefield face down, and casting a copy of the card
//! with that name (see [CR 607.2d], see [CR 707.12]).
//!
//! The permanent remembers the card ([`Memo::NotedCardName`]) beside its characteristics, so a copy
//! of it has the ability that reads the name and no name. As the permanent leaves, its waiting
//! abilities take the name with them (`vellum_kernel`'s `State::keep_notes`).
//!
//! Implements: none. Links the two abilities and hands the copy to the casting module.
//!
//! [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
//! [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712

use vellum_card::{FaceDownWay, Objects};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::state::{Memo, Zone};

/// [`KeywordEffect::PutFaceDownWithNotedName`](vellum_card::KeywordEffect::PutFaceDownWithNotedName).
/// Only a card that entered face down has its name noted: one that a rule or a replacement effect
/// kept off the battlefield is no creature that could read it. The outcome is the permanents.
#[cold]
#[inline(never)]
pub(super) fn put_face_down<L: Layout>(
    run: &mut Run<'_, '_, L>,
    objects: Objects,
    way: FaceDownWay,
) -> Result<Outcome<L>, Stop> {
    let entered = crate::actions::return_face_down::under_you(run, objects, way)?;
    let game = run.game();
    let there = entered.objects.filter(|slot| {
        let object = game.state.object(slot);
        object.zone() == Zone::Battlefield && object.face().is_face_down()
    });
    for &slot in game.state.in_game_order(game.table, there)?.iter() {
        let card = game.state.card_really_is(slot);
        game.state.remember(slot, Memo::NotedCardName(card))?;
    }
    Ok(entered)
}

/// [`KeywordEffect::MayCastCopyWithNotedName`](vellum_card::KeywordEffect::MayCastCopyWithNotedName):
/// the copy is made outside the game and may be cast for free while the ability is still resolving
/// (see CR 608.2g). One that isn't cast ceases to exist (see CR 704.5e), so declining the cast is
/// also how a player declines to make the copy. With no noted name there is nothing to copy. The
/// outcome is the spell cast, if any.
#[cold]
#[inline(never)]
pub(super) fn may_cast_copy<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let subject = run.scene().subject;
    let (source, info) = (subject.of.source, subject.info);
    let (game, resolution) = run.resolving();
    let noted = source.and_then(|source| {
        if game.state.permanent(source).is_some() {
            game.state.noted_card(source.slot)
        } else {
            game.state.carried_printed_cards(info).next()
        }
    });
    let Some(card) = noted else {
        return Ok(Outcome::NOTHING);
    };
    let copy = game.state.make_named_card_copy(game.table, card, you)?;
    let offered = Bitboard::single(copy);
    if crate::casting::start::offer(game, resolution, offered, you, true)?.is_none() {
        game.state.cease_to_exist(copy)?;
        return Ok(Outcome::NOTHING);
    }
    Ok(Outcome::acted_on(run.state(), offered))
}
