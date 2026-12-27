//! "You may prevent X of that damage" ([`vellum_card::Rewrite::MayPreventCounted`]): the question
//! put to the controller of the permanent with the ability.
//!
//! Implements: none. Asks for a prevention effect that its parent module applies.

use vellum_card::Prompt;
#[cfg(doc)]
use vellum_card::{Recipients, Replaced};
use vellum_kernel::UnsignedNumber as _;

use super::{Damage, Key};
use crate::bitboard::Bitboard;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::Game;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Recipient;

/// Whether the controller of the permanent whose ability `key` names chooses to have it leave
/// `left` of the damage `p`, which each of `tokens` tokens of a stack deals (see [CR 615.1]):
/// "Some continuous effects are prevention effects." The player dealt the damage chooses in
/// which order the effects apply (see CR 616.1), and the controller of this one whether it
/// prevents anything. The effect has had its one opportunity to affect the damage either way
/// (see CR 614.5), so a "no" is not asked about again.
///
/// Damage dealt in a run that can't stop to ask is prevented only where it is dealt to that
/// controller, as they would choose. Every step, resolution and payment that may deal some can stop
/// (`run_asks::prevention_may_ask`).
///
/// The question is about the source while that is where it dealt the damage from, and names the
/// player. The load check takes no other recipient ([`Replaced::Damage`] to
/// [`Recipients::Players`]).
///
/// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
#[cold]
#[inline(never)]
pub(super) fn chosen<L: Layout>(
    game: &mut Game<'_, L>,
    p: &Damage<L>,
    key: Key<L::Slot>,
    (left, tokens): (L::Count, u64),
) -> Result<bool, Full> {
    let (Key::Ability(by, _), Recipient::Player(player)) = (key, p.to) else {
        return Ok(false);
    };
    let you = game.state().controller(by);
    if !game.sink.asking.is_open() {
        return Ok(player == you);
    }
    let prevented = (p.amount.to_u64().saturating_sub(left.to_u64())).saturating_mul(tokens);
    let count = u16::try_from(prevented).unwrap_or(u16::MAX);
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let s = game.state();
    let about = if s.is_current(p.source) {
        Bitboard::single(p.source.slot)
    } else {
        Bitboard::EMPTY
    };
    let prompt = Prompt::may_prevent(player, count);
    let question = Decision::options(you, DecisionKind::YesNo, options, prompt).about(about);
    let answer = crate::replacement::answer(game.state, game.sink, &question)?;
    Ok(question.candidates.option(answer) == Some(Opt::Yes))
}
