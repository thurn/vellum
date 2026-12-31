//! "You may put a card an opponent owns from exile into that player's graveyard" as an effect
//! resolves ([`vellum_card::CostPart::process`]).
//!
//! The cards that can pay it, and their move, belong to the cost ([`process`]).
//!
//! Implements: none. The optional cost is one of CR 118.12.

use vellum_card::{Chosen, Measure, Prompt, Purpose};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::parts::process;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// `player` says whether to pay, and then picks the cards one at a time, which move together once
/// the last is picked. One who has too few to pick from is not asked (see [CR 118.3]): "A player
/// can't pay a cost without having the necessary resources to pay it fully." With exactly as many
/// as the cost takes, the yes picks them all. The outcome records whether they paid, for a
/// following "if you do", and the cards that moved. One that a replacement keeps in exile has
/// still paid.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_process<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
) -> Result<Outcome<L>, Stop> {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of cards");
    };
    let none = Bitboard::EMPTY;
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let (s, t) = (&*game.state, game.table);
    let able = process::candidates(s, player, None)
        .filter(|slot| chosen.filter.matches(s, t, slot, player, &words));
    if game.state.unstacked(able).count() < u32::from(n)
        || !choices::yes_no(game, resolution, player, Prompt::new(Purpose::May), none)?
    {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = none;
    for left in (1..=n).rev() {
        let offered = process::offered(game.state, game.table, player, able & !picked, left)?;
        let prompt = Prompt::new(Purpose::Process).most(u16::from(left));
        picked.insert(choices::pick_prepared(
            game, resolution, player, offered, prompt, none,
        )?);
    }
    let moved = process::pay_among(game, player, picked, able)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(moved, game.state.unstacked(moved).count())?
    })
}
