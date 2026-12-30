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

/// Chooses an opponent of the ability's controller other than the player the resolving source
/// currently enchants, each as likely ([`vellum_card::ChoiceEffect::OtherOpponentAtRandom`]).
/// Clears the remembered choice and returns [`Outcome::NOTHING`] when no other opponent exists
/// (see [CR 609.3]).
///
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
#[cold]
#[inline(never)]
pub(super) fn choose_other<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let you = run.you();
    let mut among = run.state().opponents_of(you);
    if let Some(source) = run.scene().subject.of.source {
        let enchanted = if run.state().is_current(source) {
            run.state().object(source.slot).enchanted_player()
        } else {
            run.state()
                .last_known(source)
                .and_then(vellum_kernel::last_known::LastKnown::enchanted_player)
        };
        if let Some(enchanted) = enchanted {
            among.remove(enchanted);
        }
    }
    let Some(player) = crate::combat::damage::one_at_random(run, among)?
        .in_seat_order()
        .next()
    else {
        run.clear_chosen();
        return Ok(Outcome::NOTHING);
    };
    let value = ChosenValue::Player(player);
    run.game()
        .sink
        .note(Event::ValueChosen { player: you, value });
    run.remember_chosen(value);
    Outcome::of(Bitboard::EMPTY, 1)
}

/// Chooses one player in the game, each as likely, the ability's controller among them
/// ([`vellum_card::ChoiceEffect::PlayerAtRandom`]). The players are counted by seat and a die
/// roll says which, as for a target drawn at random, so a replay or a scenario can fix it. That
/// player is "that player" for the rest of the resolution, which a reflexive ability made after
/// it keeps.
#[cold]
#[inline(never)]
pub(super) fn choose_player<L: Layout>(run: &mut Run<'_, '_, L>) -> Result<Outcome<L>, Full> {
    let you = run.you();
    let among = run.state().players();
    let game = run.game();
    let place = crate::casting::targets::random::below(game.state, game.sink, you, among.count())?;
    let place = usize::try_from(place).map_err(|_| Full::here())?;
    let Some(player) = among.in_seat_order().nth(place) else {
        return Ok(Outcome::NOTHING);
    };
    let value = ChosenValue::Player(player);
    run.game()
        .sink
        .note(Event::ValueChosen { player: you, value });
    run.remember_chosen(value);
    run.set_that_player(player);
    Outcome::of(Bitboard::EMPTY, 1)
}
