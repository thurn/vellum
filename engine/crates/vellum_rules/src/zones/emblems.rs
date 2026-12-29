//! Emblems ([CR 114](https://yawgatog.com/resources/magic-rules/#R114)).
//!
//! Implements: CR 114

use vellum_card::{CardDef, Players};

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::{Seat, SlotId as _};
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::state::{ObjectRef, Zone};
use crate::table::Capability;

use super::tokens::reclaim_token_slots;

/// Gives a player the emblem that is the game-table card `card`
/// ([CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)): "'[Player] gets an
/// emblem with [ability].' This means that [player] puts an emblem with [ability] into the
/// command zone. The emblem is both owned and controlled by that player."
#[inline]
pub fn create<L: Layout>(game: &mut Game<'_, L>, player: Seat, card: L::Card) -> Result<(), Full> {
    make_room(game)?;
    game.state.add_emblem(player, card)
}

/// [`create`] of an emblem that `giver`, a permanent that has just entered, gives. In a game with an
/// emblem that speaks of the cards exiled with the permanent that gave it, it remembers which that
/// was.
#[cold]
#[inline(never)]
pub(crate) fn create_from<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    card: L::Card,
    giver: ObjectRef<L>,
) -> Result<(), Full> {
    make_room(game)?;
    if game.table.can(Capability::LinksEmblems) {
        game.state.add_linked_emblem(player, card, giver)
    } else {
        game.state.add_emblem(player, card)
    }
}

/// The emblem's object takes a slot of the pool the tokens share, so one that a token has left is
/// freed if there is no other.
#[inline]
fn make_room<L: Layout>(game: &mut Game<'_, L>) -> Result<(), Full> {
    if !L::Slot::pool().any(|slot| game.state.object(slot).zone() == Zone::Nowhere) {
        reclaim_token_slots(game.state, game.table, game.sink, Bitboard::EMPTY)?;
    }
    Ok(())
}

/// [`Effect::GetEmblem`](vellum_card::Effect::GetEmblem): "[Player] gets an emblem with
/// [abilities]" (CR 114.2). An emblem is no object the instructions after can name, so the
/// outcome is nothing.
///
/// # Panics
///
/// If the game's table lacks the emblem: a card lists its emblems among what it creates.
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    emblem: &'static CardDef,
) -> Result<Outcome<L>, Full> {
    let card = run.game().table.index_of(emblem);
    let card = card.expect("an emblem missing from its card's tokens");
    let chosen = run.chosen_value();
    for player in run.in_turn_order(players) {
        if let Some(value) = chosen {
            make_room(run.game())?;
            run.game()
                .state
                .add_emblem_with_chosen(player, card, value)?;
        } else {
            create(run.game(), player, card)?;
        }
    }
    Ok(Outcome::NOTHING)
}
