//! Recruit ([CR 701.70]).
//!
//! [CR 701.70]: https://yawgatog.com/resources/magic-rules/#R70170

use vellum_card::{CardDef, Players, Types};
use vellum_kernel::Number as _;

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::zones::drawing;
use crate::zones::tokens::{self, TokenEntry};

/// [`KeywordEffect::Recruit`](vellum_card::KeywordEffect::Recruit) ([CR 701.70a]): "'Recruit'
/// means 'Draw a card, then discard a card. If you discarded a nonland card this way, create a
/// 1/1 white Human Soldier creature token.'" A player who discards no card, because their hand is
/// empty or an effect stops the discard, discarded no nonland card and creates nothing. Each
/// player does it in turn order. The outcome is the tokens created.
///
/// [CR 701.70a]: https://yawgatog.com/resources/magic-rules/#R70170a
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    token: &'static CardDef,
) -> Result<Outcome<L>, Stop> {
    let mut created = Bitboard::EMPTY;
    for player in run.in_turn_order(players) {
        let (game, resolution) = run.resolving();
        drawing::draw(game, player, L::Count::ONE)?;
        let discarded = discard::discard_cards(game, resolution, player, 1)?;
        // A card in a graveyard has its front face's characteristics (see CR 712.6a).
        let nonland = discarded.filter(|slot| {
            !game
                .state
                .copiable(slot)
                .types(game.table)
                .contains(Types::LAND)
        });
        if !nonland.is_empty() {
            let what = tokens::predefined(game.table, token);
            created |= tokens::create(game, player, what, L::Count::ONE, TokenEntry::default())?;
        }
    }
    Ok(Outcome::acted_on(run.state(), created))
}
