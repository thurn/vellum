//! Investigate ([CR 701.16]).
//!
//! [CR 701.16]: https://yawgatog.com/resources/magic-rules/#R70116

use vellum_card::{CardDef, Players};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::zones::tokens::{self, TokenEntry};

/// [`KeywordEffect::Investigate`](vellum_card::KeywordEffect::Investigate) ([CR 701.16a]):
/// "“Investigate” means “Create a Clue token.”" Investigating `count` times creates that many
/// Clues one after another, not together, so an effect that adds a token to those created applies
/// to each. Each player does it in turn order. The outcome is the tokens created.
///
/// [CR 701.16a]: https://yawgatog.com/resources/magic-rules/#R70116a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    count: u8,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let mut created = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        for _ in 0..count {
            let game = run.game();
            let what = tokens::predefined(game.table, token);
            created |= tokens::create(game, player, what, L::Count::ONE, TokenEntry::default())?;
        }
    }
    Ok(Outcome::acted_on(run.state(), created))
}
