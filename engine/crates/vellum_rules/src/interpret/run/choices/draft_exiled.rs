//! "Starting with you, each player chooses one of the exiled cards and puts it onto the
//! battlefield" ([`vellum_card::ChoiceEffect::DraftExiled`]).
//!
//! Implements: none. The rules on these choices and on entering belong to other modules.

use vellum_card::{Objects, Players, Prompt, Purpose, Types};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::zones::put_onto_battlefield_under;

/// From the controller and in turn order, each player picks one card exiled this way that nobody
/// has picked, and it enters under their control before the next pick. A card that can't enter,
/// such as an Aura with nothing to enchant or an instant card that was face down, stays in exile
/// and counts as picked. The last card is taken without a question. The outcome is the cards
/// picked.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    tapped: bool,
) -> Result<Outcome<L>, Stop> {
    let mut left = run.scene().objects(Objects::ExiledThisWay);
    let Some(mut player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    // A player who has left the game takes no turn choosing.
    if !run.state().players().contains(player) {
        player = run.state().next_player(player);
    }
    let mut picked = Bitboard::EMPTY;
    while !left.is_empty() {
        let card = if let Some(last) = run.state().unstacked(left).sole() {
            last
        } else {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose);
            choices::pick(game, resolution, player, left, prompt)?
        };
        left.remove(card);
        picked.insert(card);
        let game = run.game();
        let types = game.state.copiable(card).types(game.table);
        if !types.intersects(Types::INSTANT.union(Types::SORCERY))
            && !crate::objects::face_down::hides_instant_or_sorcery(game.state, game.table, card)
        {
            put_onto_battlefield_under(game, player, Bitboard::single(card), tapped)?;
        }
        player = run.state().next_player(player);
    }
    Ok(Outcome::acted_on(run.state(), picked))
}
