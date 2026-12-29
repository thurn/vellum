//! Value-limited library exiles and immediate cast-or-hand offers.
//!
//! Implements: none. Delegates library exiles, free casts, and hand moves to their owning modules.

use core::cell::Cell;

use vellum_card::{Amount, Objects, Players};

use crate::actions::exile::from_top_until;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Reason;
use crate::state::Zone;
use crate::zones;

/// [`vellum_card::ChoiceEffect::ExileThroughValue`]: for each player in `players` in turn order
/// (see [CR 101.4]), exiles cards from the top of their library one at a time until the total mana
/// value of cards exiled from that library reaches `threshold` or greater, or until the library is
/// empty (see [CR 609.3]). Lands and other cards with no mana cost add 0, and X is 0 (see
/// [CR 202.3a]). All exiled card identities, including the card that pushes the total over
/// `threshold`, are kept in the resolving set for subsequent instructions.
///
/// [CR 101.4]: https://yawgatog.com/resources/magic-rules/#R1014
/// [CR 202.3a]: https://yawgatog.com/resources/magic-rules/#R2023a
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(super) fn exile_through_value<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    threshold: u8,
) -> Result<Outcome<L>, Stop> {
    let mut all_exiled = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let total = Cell::new(0u64);
        let (cards, _) = from_top_until(run.game(), player, Reason::Exile, |game, slot| {
            let value = game.state.mana_value(game.table, slot);
            total.set(total.get().saturating_add(value));
            total.get() >= u64::from(threshold)
        })?;
        for &card in cards.iter() {
            if let Some(current) = run.state().current(card) {
                all_exiled.insert(current.reference().slot);
            }
        }
    }
    run.now_exiled(all_exiled)?;
    run.keep_exiled(all_exiled);
    Ok(Outcome::acted_on(run.state(), all_exiled))
}

/// [`vellum_card::ChoiceEffect::CastWithinOrHand`]: evaluates `ceiling` once as the instruction
/// runs and offers the controller an immediate free cast of `card` if its mana value is less than
/// or equal to `ceiling` (see [CR 608.2g]). If the card is too expensive, has no legal cast, or the
/// player declines the offer, puts `card` into its owner's hand instead (see [CR 400.3]).
///
/// [CR 400.3]: https://yawgatog.com/resources/magic-rules/#R4003
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
#[cold]
#[inline(never)]
pub(super) fn cast_within_or_hand<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: Objects,
    ceiling: Amount,
) -> Result<Outcome<L>, Stop> {
    let cards = run.scene().objects(card);
    if cards.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let limit = run.scene().value(ceiling)?;
    let below = limit.saturating_add(1);
    let player = run.you();
    let (game, resolution) = run.resolving();
    let cast = crate::casting::start::offer_free_below(game, resolution, cards, player, below)?;
    if !cast.is_empty() {
        return Ok(Outcome::acted_on(run.state(), cast));
    }
    zones::move_all_by(game, player, cards, Zone::Hand, Reason::Effect)?;
    Ok(Outcome::acted_on(run.state(), cards))
}

/// [`vellum_card::ChoiceEffect::CastCounteredInExile`]: offers the countered card without paying
/// its mana cost only if the preceding counter put it into exile (see [CR 608.2g]). A spell that
/// was not countered, a copy of a spell, or a card moved to another zone instead of exile is not
/// offered.
///
/// [CR 608.2g]: https://yawgatog.com/resources/magic-rules/#R6082g
#[cold]
#[inline(never)]
pub(super) fn cast_countered_in_exile<L: Layout>(
    run: &mut Run<'_, '_, L>,
) -> Result<Outcome<L>, Stop> {
    let cards = run.scene().objects(Objects::Those);
    let in_exile = cards.filter(|slot| {
        run.state().object(slot).zone() == Zone::Exile && run.state().card_behind(slot).is_some()
    });
    if in_exile.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let player = run.you();
    let (game, resolution) = run.resolving();
    let cast = crate::casting::start::offer_free(game, resolution, in_exile, player)?;
    Ok(Outcome::acted_on(run.state(), cast))
}
