//! A delayed triggered ability that carries a card and a player.
//!
//! Implements: none. Creates the ability; the parent module owns the rules.

use vellum_card::{Objects, Players};

use super::{only_turn, source};
use crate::card::AbilityIx;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::stack::trigger;

/// [`super::instruction`] for an ability that names a player too, as "That player puts this card from its
/// owner's graveyard onto the battlefield under their control at the beginning of the next end
/// step" does. Both are settled now (see [CR 608.2h]): "the answer is determined only once, when the
/// effect is applied." With the card gone from where `card` says it is, or no such player, the
/// ability could do nothing, so none is created.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn with_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
    card: Objects,
    player: Players,
) -> Result<Outcome<L>, Full> {
    if card == Objects::Those {
        return in_their_next_turn(run, ability, player);
    }
    let scene = run.scene();
    let (Some(card), Some(player)) = (scene.objects(card).sole(), scene.players(player).sole())
    else {
        return Ok(run.outcome());
    };
    let (game, resolution) = run.resolving();
    let of = source(resolution, ability);
    let turn = only_turn(game.state, trigger::ability(game.table, &of).trigger());
    let card = game.state.object_ref(card);
    (game.state).delay_trigger_carrying_player(
        of,
        Some(card),
        player,
        L::Count::default(),
        turn,
    )?;
    Ok(run.outcome())
}

/// [`with_player`] of what the instruction before acted on, for a step of the next turn that `player`
/// takes ([`vellum_card::Trigger::during_their_next_turn`]). With none of those objects the ability
/// could do nothing, so none is created.
fn in_their_next_turn<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
    player: Players,
) -> Result<Outcome<L>, Full> {
    let scene = run.scene();
    let (objects, player) = (scene.objects(Objects::Those), scene.players(player).sole());
    if let Some(player) = player
        && !objects.is_empty()
    {
        let (game, resolution) = run.resolving();
        let of = source(resolution, ability);
        (game.state).delay_trigger_in_turn_of(game.sink, of, objects, player)?;
    }
    Ok(run.outcome())
}

/// [`super::instruction`] for a delayed triggered ability that carries `player` alone, as "Its
/// controller may draw up to two cards at the beginning of the next turn's upkeep" does. The
/// player is settled now (see [CR 608.2h]): "the answer is determined only once, when the effect
/// is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(crate) fn for_player<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: AbilityIx,
    player: Players,
) -> Result<Outcome<L>, Full> {
    let Some(player) = run.scene().players(player).sole() else {
        return Ok(run.outcome());
    };
    let (game, resolution) = run.resolving();
    let of = source(resolution, ability);
    let turn = only_turn(game.state, trigger::ability(game.table, &of).trigger());
    (game.state).delay_trigger_carrying_player(of, None, player, L::Count::default(), turn)?;
    Ok(run.outcome())
}
