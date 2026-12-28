//! Carrying out the instructions of an ability that is on no stack, such as the body of a static
//! ability's replacement effect.
//!
//! Implements: none. The replacement effects that have instructions are in `crate::replacement`.

use vellum_card::Effect;

use super::{Run, resolve_own};
use crate::card::Flow;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::resolution::Resolution;

/// [`resolve_own`] of an ability that is on no stack, as the body of a static ability's replacement
/// effect: until it ends, the sink names the ability's controller
/// ([`Sink::resolving_for`](crate::replacement::event::Sink::resolving_for)).
pub(crate) fn resolve_apart<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
) -> Flow {
    let outer = (game.sink.resolving_for).replace(resolution.entry.controller());
    let flow = resolve_own(game, resolution);
    game.sink.resolving_for = outer;
    flow
}

/// Carries out `effect`, the instructions of a replacement of draws, in place of `player`'s draw, as a
/// resolution carries out instructions, with `player` as "that player"
/// (see [CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
/// word 'instead' are replacement effects." The card table holds only such replacements whose
/// body is data (`vellum_kernel::replacement::instead_of_drawing`).
pub(crate) fn instead_of_drawing<'a, L: Layout>(
    game: &mut Game<'a, L>,
    resolution: &mut Resolution<'a, L>,
    player: Seat,
    effect: &'static Effect,
) -> Flow {
    let outer = (game.sink.resolving_for).replace(resolution.entry.controller());
    let flow = Run::new(game, resolution)
        .for_player(player)
        .carry_out(effect);
    game.sink.resolving_for = outer;
    flow
}
