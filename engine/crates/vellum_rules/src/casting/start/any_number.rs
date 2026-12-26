//! The offer to cast any number of cards, or of copies of them, one after another as an effect
//! resolves.
//!
//! Implements: none. The parent module declares casting during a resolution.

use vellum_card::{CastFace, CastTerms};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::resolution::Resolution;

use super::offer_spell;

/// "You may cast any number of spells from among them": offers `player` one of `cards` after
/// another, until they decline or none left can be cast. Each spell is put on the stack and paid
/// for before the next is offered (see CR 608.2g), so one card may be cast because of another. A
/// card whose cast is over is offered no more, wherever it is. With `copy`, "Copy them. You may
/// cast any number of the copies": each spell is a copy of its card, made as it is chosen, and one
/// copy of each is offered. With [`CastFace::Played`], "you may play lands and cast spells from
/// among them": a land is offered while its player has a land play left on their own turn. With
/// `most`, "up to": no offer follows that many casts. The slots of the spells cast and the lands
/// played.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn offer_any_number<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    mut cards: Bitboard<L::Slot>,
    player: Seat,
    terms: CastTerms,
    below: Option<i64>,
    copy: bool,
    face: CastFace,
    shared: u64,
    most: Option<u8>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut cast = Bitboard::EMPTY;
    while most.is_none_or(|most| cast.count() < u32::from(most))
        && let Some(spell) = offer_spell(
            game, resolution, cards, player, terms, below, copy, face, None, shared,
        )?
    {
        cast.insert(spell.slot);
        cards.remove(spell.card);
    }
    Ok(cast)
}
