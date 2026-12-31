//! "Choose creatures you control one at a time until each has been chosen", then something for
//! each by its place in that order ([`vellum_card::ChoiceEffect::ModifyInChosenOrder`]).
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{Effect, Objects, Players, Prompt, Purpose};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Every choice is made first, and then `then` is carried out for each creature in the order
/// chosen, with no priority in between (see CR 608.2c, see CR 608.2d). Each token of a stack takes
/// its own place in the order. The outcome is every creature chosen.
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    objects: Objects,
    then: &'static Effect,
) -> Result<Outcome<L>, Stop> {
    let mut left = run.scene().objects(objects);
    let Some(chooser) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let mut order = Vec::new();
    while let Some(first) = left.min(|slot| slot) {
        let picked = if left.one_per_stack().several() {
            let (game, resolution) = run.resolving();
            let prompt = Prompt::new(Purpose::Choose);
            choices::pick(game, resolution, chooser, left, prompt)?
        } else {
            first
        };
        let one = crate::zones::tokens::stack::split_one(run.game.state, run.game.sink, picked)?;
        // The rest of a stack of tokens is still to be chosen.
        if one == picked {
            left.remove(picked);
        }
        order.push(one);
    }
    let mut chosen = Bitboard::EMPTY;
    for (before, slot) in (0_u32..).zip(order) {
        let before = L::Count::try_from_i64(i64::from(before)).ok_or(crate::fixed::Full::here())?;
        run.keep_chosen_before(before);
        run.registers.outcome = Outcome::acted_on(run.state(), Bitboard::single(slot));
        run.carry_out(then)?;
        chosen.insert(slot);
    }
    run.keep_chosen_before(L::Count::from(0_u8));
    Ok(Outcome::acted_on(run.state(), chosen))
}
