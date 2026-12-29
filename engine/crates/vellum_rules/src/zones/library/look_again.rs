//! "Look at the top five cards of your library. As many times as you choose, you may pay 1
//! life ..." ([`vellum_card::KeywordEffect::LookAgainForLife`]).
//!
//! Implements: none. Applies the parent module's rules to a repeated look.

use super::{put_rest, top};
use crate::actions::search::shuffle_then_put_on_top;
use crate::card::{Prompt, Purpose};
use crate::casting::payment::may_pay_life;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::zones;
use vellum_card::{LibraryOrder, LibraryRest, Place};

/// The controller looks at the top `n` cards of their library and, while they pay `life`,
/// puts those cards on the bottom in an order of their choice and looks at the next `n`
/// (see CR 608.2d). Declining, or being unable to pay, ends it: the library is shuffled and
/// the cards looked at last go on top in an order of their choice. The life is paid before
/// the cards move, and no other player learns any of the cards or their order.
#[cold]
#[inline(never)]
pub(crate) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    n: u8,
    life: u8,
) -> Result<Outcome<L>, crate::card::Stop> {
    let player = run.you();
    let life = L::Life::from(life);
    loop {
        let looked = top(run.state(), player, u32::from(n));
        let (game, resolution) = run.resolving();
        zones::look_at(game, player, looked);
        let pay = Prompt::new(Purpose::PayLife);
        if looked.is_empty() || !may_pay_life(game, resolution, player, life, pay, looked)? {
            shuffle_then_put_on_top(game, resolution, player, looked, None)?;
            return Ok(Outcome::acted_on(run.state(), looked));
        }
        let bottom = Prompt::new(Purpose::Arrange).places(Place::Bottom, Place::Bottom);
        let rest = LibraryRest::Bottom(LibraryOrder::Any);
        put_rest(game, resolution, player, looked, rest, (bottom, bottom))?;
    }
}
