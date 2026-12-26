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

use vellum_card::{CastBudget, Stat};

use super::offer_spell;

/// "You may cast any number of spells from among them": offers `player` one of `cards` after
/// another, until they decline or none left can be cast. Each spell is put on the stack and paid
/// for before the next is offered (see CR 608.2g), so one card may be cast because of another. A
/// card whose cast is over is offered no more, wherever it is. With `copy`, "Copy them. You may
/// cast any number of the copies": each spell is a copy of its card, made as it is chosen, and one
/// copy of each is offered. With [`CastFace::Played`], "you may play lands and cast spells from
/// among them": a land is offered while its player has a land play left on their own turn. With
/// `most`, "up to": no offer follows that many casts, and with a total mana value each offer
/// is of the spells that still fit beside those cast. The slots of the spells cast and the lands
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
    most: Option<CastBudget>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let mut cast = Bitboard::EMPTY;
    let mut left = most.and_then(|most| most.total_mana_value).map(i64::from);
    while most.is_none_or(|most| cast.count() < u32::from(most.spells)) {
        // A spell fits if its mana value is below one more than what is left of the total.
        let fits = left.map(|left| left.saturating_add(1));
        let below = fits.map_or(below, |fits| Some(below.map_or(fits, |b| b.min(fits))));
        let Some(spell) = offer_spell(
            game, resolution, cards, player, terms, below, copy, face, None, shared,
        )?
        else {
            break;
        };
        if let Some(left) = &mut left {
            let spent = game
                .state
                .filter_stat(game.table, spell.slot, Stat::ManaValue);
            *left = left.saturating_sub(spent);
        }
        cast.insert(spell.slot);
        cards.remove(spell.card);
    }
    Ok(cast)
}
