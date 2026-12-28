//! "That player exiles the top card of one of their opponents' libraries face down"
//! ([`vellum_card::PlayersEffect::ExileOpponentTopFaceDown`]).
//!
//! Implements: none. Moves a card face down into exile (see CR 406.3).

use vellum_card::Players;
use vellum_kernel::PlayerSet;
use vellum_kernel::memos::LinkKind;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::objects::linked;
use crate::replacement::event::Reason;
use crate::zones;

/// Has each of `players` in turn order choose one of their opponents and exile the top card of that
/// opponent's library face down, linked to the source of what is resolving. The player who exiled a
/// card may look at it, and no other player may. An opponent with no library can't be chosen while
/// another has one (see [CR 608.2d]): "The player can’t choose an option that’s illegal or impossible".
/// The outcome is the cards exiled.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
) -> Result<Outcome<L>, Stop> {
    let source = run.resolution().source();
    let mut all = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let s = run.state();
        let with_cards = (s.opponents_of(player))
            .filter(|opponent| s.library_cards_from_top(opponent).next().is_some());
        let mut opponents = s.players_in_turn_order_from(player, with_cards);
        let Some(first) = opponents.next() else {
            continue;
        };
        let opponent = if opponents.clone().next().is_some() {
            choices::ask_opponent(run, player, first, opponents)?
        } else {
            first
        };
        let Some(top) = run.state().library_cards_from_top(opponent).next() else {
            continue;
        };
        let top = Bitboard::single(top);
        run.remember(top)?;
        zones::exile_face_down_by(run.game(), player, top, Reason::Exile)?;
        let exiled = run.now_exiled(top)?.objects;
        run.keep_exiled(exiled);
        if let Some(source) = source {
            linked::link(run.game(), exiled, source, LinkKind::ExiledWith)?;
        }
        let game = run.game();
        (game.state).allow_exile_look(exiled, PlayerSet::only(player))?;
        zones::look_at(game, player, exiled);
        all |= exiled;
    }
    Ok(Outcome::acted_on(run.state(), all))
}
