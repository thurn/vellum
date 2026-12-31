//! Linking cards in exile to the tokens created for them, whose ability returns "the exiled card".
//!
//! Each card remembers each token ([`Memo::ExiledFor`](vellum_kernel::memos::Memo::ExiledFor)). So
//! the token's ability finds the card after the token has left the battlefield, and whether or not
//! the permanent that created the token is still there. An ability that the token copied and that
//! names a card the token exiled doesn't find it. A copy of the token is another object, which no
//! card remembers.
//!
//! Implements: none. The linked abilities are those of `objects::linked`.

use vellum_card::Objects;
use vellum_kernel::memos::LinkKind;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::objects::linked;
use crate::state::Zone;
use crate::zones::tokens::stack::split_one;

/// [`KeywordEffect::LinkExiled`](vellum_card::KeywordEffect::LinkExiled): each of `cards` that is
/// in exile is linked to each of the permanents `to`. Identical tokens kept as one stack are taken
/// apart, since each of them is linked and they leave one at a time. The outcome is that of the
/// instruction before, with every token that was taken apart.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    cards: Objects,
    to: Objects,
) -> Result<Outcome<L>, Full> {
    let cards = run.scene().objects(cards) & run.state().in_zone(Zone::Exile);
    let permanents = run.scene().objects(to) & run.state().permanents().slots();
    if cards.is_empty() || permanents.is_empty() {
        return Ok(run.outcome());
    }
    let mut apart = Bitboard::EMPTY;
    for slot in permanents.one_per_stack().sorted(|slot| slot) {
        loop {
            let game = run.game();
            let one = split_one(game.state, game.sink, slot)?;
            apart.insert(one);
            let token = game.state.object_ref(one);
            linked::link(game, cards, token, LinkKind::ExiledFor)?;
            if one == slot {
                break;
            }
        }
    }
    Ok(Outcome {
        objects: apart,
        ..run.outcome()
    })
}
