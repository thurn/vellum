//! Some of the cards looked at put into the graveyard and the rest on top of that library
//! ([`KeywordEffect::BuryThoseRestOnTop`](vellum_card::KeywordEffect::BuryThoseRestOnTop)).
//!
//! Implements: none. The library module declares the order in which the cards go.

use vellum_card::Objects;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::Zone;
use crate::zone::Place;

use super::in_any_order::arrange_in_place;

/// "Put [those] into that player's graveyard and the rest on top of their library in any
/// order." The rest are the cards of `among` that aren't [`Objects::Those`], and the player
/// performing the instruction arranges them. A card put into a graveyard may shuffle itself
/// into the library instead (see CR 614.1a). Each card of that library is then a new object
/// (see CR 701.20d), yet the effect still puts the rest on top, so each is found again by
/// which card it is. Two copies of one card can't be told apart, so either will do.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    among: Objects,
) -> Result<Outcome<L>, Stop> {
    let among = run.scene().objects(among);
    let chosen = run.scene().objects(Objects::Those);
    let s = run.state();
    let rest: Vec<_> = s
        .unstacked(among & !chosen & s.in_zone(Zone::Library))
        .fold(Vec::new(), |mut rest, slot| {
            let owner = s.object(slot).owner();
            rest.push((s.object_ref(slot), s.card_really_is(slot), owner));
            rest
        });
    let moved = crate::zones::put_into_graveyard_instruction(run, Objects::Those)?;
    let s = run.state();
    let library = s.in_zone(Zone::Library);
    let mut found = Bitboard::<L::Slot>::EMPTY;
    for &(card, _, _) in rest.iter().filter(|(card, ..)| s.is_current(*card)) {
        found |= Bitboard::single(card.slot);
    }
    for &(card, which, owner) in &rest {
        if s.is_current(card) {
            continue;
        }
        let same = (library & !found)
            .filter(|slot| s.card_really_is(slot) == which && s.object(slot).owner() == owner);
        if let Some(slot) = same.min(|slot| slot) {
            found |= Bitboard::single(slot);
        }
    }
    let taker = run.taker();
    let (game, resolution) = run.resolving();
    game.state.look(game.sink, taker, found);
    arrange_in_place(game, resolution, taker, found, Place::Top)?;
    Ok(moved)
}
