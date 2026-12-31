//! "Unless they put a card from their hand on top of their library": the payer picks the card
//! as an effect resolves, or declines.
//!
//! Implements: none. Pays one shape of the optional cost that the payment module declares.

use vellum_card::{Chosen, CostAction, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::{Part, Place, Stop};
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::state::{Zone, ZoneKey};

/// `player` puts a card from their hand that `chosen` accepts on top of their library, or
/// declines (see CR 118.12a). A player with no such card can't pay and is not asked
/// ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay it
/// fully." The question is a yes or no about the cards, then the pick. Returns whether they paid.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_put_on_top<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let hand = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    let cards = chosen
        .filter
        .select(game.state, game.table, hand, player, &words);
    let prompt = Prompt::new(Purpose::Discard)
        .most(1)
        .places(Place::Top, Place::None);
    let whether = prompt.part(Part::Whether);
    if cards.is_empty() || !choices::yes_no(game, resolution, player, whether, cards)? {
        return Ok(false);
    }
    let card = choices::pick_shown(game, resolution, player, cards, prompt)?;
    let paid = (CostAction::PutOnTop, chosen);
    super::pay_while_resolving(game, resolution, paid, player, Bitboard::single(card))?;
    Ok(true)
}
