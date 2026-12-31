//! Costs that exile cards from the payer’s graveyard as an effect resolves.
//!
//! Implements: none. Pays for an effect that its parent module offers to prevent.

use vellum_card::{Chosen, CostAction, CostPart, Place};

use super::optional::pay_while_resolving;
use crate::bitboard::Bitboard;

use crate::card::{Prompt, Purpose, Stop};
use crate::casting::parts::graveyard_top;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::state::ZoneKey;

/// Whether `player` exiled the cards on top of their graveyard that `part` asks for
/// ([`CostPart::ExileTopOfGraveyard`]), so that the effect does not happen. It is one question
/// about those cards, since their order settles which they are. A player with too few can't pay and
/// is not asked (see CR 118.3).
#[cold]
#[inline(never)]
pub(super) fn unless_exiled_top<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    part: &CostPart,
) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let found = graveyard_top::cards(game.state, game.table, player, None, part, &words);
    let Some(cards) = found else {
        return Ok(false);
    };
    let count = u16::try_from(game.state.unstacked(cards).count()).map_err(|_| Full::here())?;
    let prompt = Prompt::new(Purpose::MayPay)
        .count(count)
        .places(Place::Exile, Place::None);
    if !choices::yes_no(game, resolution, player, prompt, cards)? {
        return Ok(false);
    }
    graveyard_top::exile(game.state, game.table, game.sink, player, part, cards)?;
    Ok(true)
}

/// Opens a card picker with a way to decline the exile cost as the ability resolves
/// (see CR 118.12). With no eligible cards the player cannot pay (see CR 118.3).
#[cold]
#[inline(never)]
pub(super) fn unless_exiled_one<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let graveyard = game.state.zone(ZoneKey::Of(player, chosen.zone));
    let cards = chosen.filter.select(
        game.state,
        game.table,
        game.state.only_cards(graveyard),
        player,
        &words,
    );
    if cards.is_empty() {
        return Ok(false);
    }
    let prompt = Prompt::new(Purpose::ExileCost).most(1);
    let picked = resolution.described_by(chosen.filter, |resolution| {
        choices::pick_or_end_about(game, resolution, player, cards, prompt, about)
    })?;
    let Some(card) = picked else {
        return Ok(false);
    };
    pay_while_resolving(
        game,
        resolution,
        (CostAction::Exile, chosen),
        player,
        Bitboard::single(card),
    )?;
    Ok(true)
}
