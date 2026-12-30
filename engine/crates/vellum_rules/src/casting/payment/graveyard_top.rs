//! "Unless you exile the top creature card of your graveyard", offered as an effect resolves.
//!
//! Implements: none. Pays for an effect that its parent module offers to prevent.

use vellum_card::{CostPart, Place};

use crate::card::{Prompt, Purpose, Stop};
use crate::casting::parts::graveyard_top;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;

/// Whether `player` exiled the cards on top of their graveyard that `part` asks for
/// ([`CostPart::ExileTopOfGraveyard`]), so that the effect does not happen. It is one question
/// about those cards, since their order settles which they are. A player with too few can't pay and
/// is not asked (see CR 118.3).
#[cold]
#[inline(never)]
pub(super) fn unless_exiled<L: Layout>(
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
    let count = u16::try_from(cards.count()).map_err(|_| Full::here())?;
    let prompt = Prompt::new(Purpose::MayPay)
        .count(count)
        .places(Place::Exile, Place::None);
    if !choices::yes_no(game, resolution, player, prompt, cards)? {
        return Ok(false);
    }
    graveyard_top::exile(game.state, game.table, game.sink, player, part, cards)?;
    Ok(true)
}
