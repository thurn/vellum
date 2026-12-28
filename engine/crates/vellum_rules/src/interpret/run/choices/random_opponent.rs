//! "Choose an opponent at random" ([`vellum_card::ChoiceEffect::OpponentAtRandom`]).
//!
//! Implements: none. No rule but the card's words says how the opponent is chosen.

use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;

/// Chooses one opponent of the ability's controller, each as likely, and with `spared` only one
/// that the ability's source didn't attack during the controller's last combat. An opponent who
/// can't be attacked can be chosen too. The outcome is that something was done, or nothing with no
/// such opponent (see [CR 609.3]): "If an effect attempts to do something impossible, it does only as
/// much as possible."
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(super) fn choose<L: Layout>(
    run: &mut Run<'_, '_, L>,
    spared: bool,
) -> Result<Outcome<L>, Full> {
    let you = run.you();
    let source = run.scene().subject.of.source;
    let mut among = run.state().opponents_of(you);
    // A source that has left is another object, which attacked nobody (see CR 400.7).
    if spared
        && let Some(source) = source.filter(|&source| run.state().is_current(source))
        && let Some(attacked) = run.state().attacked_last_combat(source.slot, you)
    {
        among.remove(attacked);
    }
    let Some(player) = crate::combat::damage::one_at_random(run, among)?
        .in_seat_order()
        .next()
    else {
        return Ok(Outcome::NOTHING);
    };
    let value = ChosenValue::Player(player);
    run.game()
        .sink
        .note(Event::ValueChosen { player: you, value });
    run.remember_chosen(value);
    Outcome::of(Bitboard::EMPTY, 1)
}
