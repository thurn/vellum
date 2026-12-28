//! Discover ([CR 701.57](https://yawgatog.com/resources/magic-rules/#R70157)).
//!
//! Implements: CR 701.57

use vellum_card::{Act, Amount, Effect, Players, Types};
use vellum_kernel::Number as _;

use super::exile;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::start;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::{EventKind, Reason};
use crate::resolution::Resolution;
use crate::state::Zone;
use crate::zones;

/// `player` discovers `value` ([CR 701.57a]): "“Discover N” means “Exile cards from the top of your
/// library until you exile a nonland card with mana value N or less. You may cast that card without
/// paying its mana cost if the resulting spell’s mana value is less than or equal to N. If you
/// don’t cast it, put that card into your hand. Put the remaining exiled cards on the bottom of
/// your library in a random order.”"
///
/// Returns the discovered card's slot with its mana value as it was in exile, or `None` where no
/// card was discovered ([CR 701.57c]): "If the final card exiled during the process described in
/// rule 701.57a has mana value N or less, it is the “discovered card,” regardless of whether it was
/// cast or put into a player’s hand." Where the whole library was exiled, its last card is the final
/// one, so a land there, of mana value 0, is the discovered card though it is neither cast nor put
/// into the hand.
///
/// The player has discovered once all of it is done ([CR 701.57b]): "A player has “discovered”
/// after the process described in 701.57a is complete, even if some or all of those actions were
/// impossible." So abilities that trigger on it do so with an empty library too.
///
/// [CR 701.57a]: https://yawgatog.com/resources/magic-rules/#R70157a
/// [CR 701.57b]: https://yawgatog.com/resources/magic-rules/#R70157b
/// [CR 701.57c]: https://yawgatog.com/resources/magic-rules/#R70157c
pub(crate) fn discover<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    value: i64,
) -> Result<Option<(L::Slot, i64)>, Stop> {
    let mana_value = |game: &Game<'_, L>, slot| {
        i64::try_from(game.state.mana_value(game.table, slot)).unwrap_or(i64::MAX)
    };
    let (cards, found) = exile::from_top_until(game, player, Reason::Discover, |game, slot| {
        !(game.state.types(game.table, slot)).intersects(Types::LAND)
            && mana_value(game, slot) <= value
    })?;
    // Each of the actions is an event of its own to an ability that says "one or more".
    game.state.end_event();
    let discovered = (cards.iter().last())
        .map(|card| (card.slot, mana_value(game, card.slot)))
        .filter(|&(_, last)| last <= value);
    if let Some(slot) = found {
        let card = game.state.object_ref(slot);
        if !start::offer_free_at_most(game, resolution, slot, player, value)? {
            zones::move_to_by(game, player, card, Zone::Hand, Reason::Effect)?;
        }
        game.state.end_event();
    }
    // A card that was cast or put into the hand is a new object (see CR 400.7), so it is not among
    // those still in exile.
    let rest: Bitboard<L::Slot> = (cards.iter().copied())
        .filter(|&card| game.state.is_current(card))
        .map(|card| card.slot)
        .collect();
    zones::library::put_on_bottom_in_random_order(game, player, rest)?;
    if game.table.listens_anywhere().hears(EventKind::Acted) {
        let value = L::Count::try_from_i64(value).ok_or(Full::here())?;
        let (s, t) = (&mut *game.state, game.table);
        crate::stack::trigger::player_acted_amount(s, t, player, Act::Discovers, value)?;
    }
    Ok(discovered)
}

/// [`Effect::Discover`]: "[Player] discovers [value]", and then `then`, only if a card was
/// discovered. The value is read once, before any card is exiled. The outcome that `then`, or the
/// instruction after, reads is the discovered card and its mana value (see [`discover`]), and
/// nothing where no card was discovered.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    value: Amount,
    then: Option<&'static Effect>,
) -> Result<Outcome<L>, Stop> {
    let value = run.scene().value(value)?.max(0);
    let Some(player) = run.one(players) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let Some((slot, mana_value)) = discover(game, resolution, player, value)? else {
        return Ok(Outcome::NOTHING);
    };
    let discovered = Outcome {
        did: true,
        ..Outcome::of_count(
            Bitboard::single(slot),
            L::Count::try_from_i64(mana_value).ok_or(Full::here())?,
        )
    };
    let Some(then) = then else {
        return Ok(discovered);
    };
    run.carry_out_after(discovered, then)?;
    Ok(run.outcome())
}
