//! The link between a token and the object whose ability created it, for "all tokens created with
//! this enchantment" to find ([`vellum_card::Filter::CreatedWithThis`]).
//!
//! Implements: none. Links tokens for the linked abilities of their creator to read (see CR 607.2).

use vellum_kernel::memos::LinkKind;

use crate::bitboard::Bitboard;
use crate::card::CardDef;
use crate::fixed::Full;
use crate::game::Game;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::resolution::Resolution;
use crate::state::{Memo, Zone};
use crate::table::{Capability, GameTable};

/// Whether each token of the kind `token` remembers what created it, so that it is created one
/// instruction at a time: an ability of the token names that object (see CR 201.5a), or a card of
/// the game finds the tokens created with it.
pub(crate) fn remembers_source(t: &GameTable, token: &'static CardDef) -> bool {
    t.can(Capability::LinksCreatedTokens)
        || (t.can(Capability::NamesCreator) && token.names_creator())
}

/// Links `tokens`, which the resolving spell or ability has just created, to its source, even one
/// that has left since (see [CR 113.7a]): "Once activated or triggered, an ability exists on the
/// stack independently of its source." The tokens stay linked whoever controls them later. One
/// test in a game no card of which asks.
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
#[inline]
pub(crate) fn link_to_source<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    tokens: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if !game.table.can(Capability::LinksCreatedTokens) {
        return Ok(());
    }
    link_now(game, resolution, tokens)
}

#[cold]
#[inline(never)]
fn link_now<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    tokens: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let Some(source) = resolution.source() else {
        return Ok(());
    };
    // A copy of an Aura with nothing to enchant was never created (see CR 303.4i).
    let entered = tokens & game.state.in_zone(Zone::Battlefield);
    // An instruction made of others may name a token that one of them has linked already.
    let unlinked = entered & !(game.state).linked(LinkKind::PutOntoBattlefieldWith, source);
    let memo = Memo::linked(LinkKind::PutOntoBattlefieldWith, source);
    for &slot in game.state.in_game_order(game.table, unlinked)?.iter() {
        game.state.remember(slot, memo)?;
    }
    Ok(())
}

/// The outcome of a resolving instruction that created `tokens`, each linked to the source of the
/// spell or ability ([`link_to_source`]).
pub(crate) fn created<L: Layout>(
    run: &mut Run<'_, '_, L>,
    tokens: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Full> {
    let (game, resolution) = run.resolving();
    link_to_source(game, resolution, tokens)?;
    Ok(Outcome::acted_on(run.state(), tokens))
}
