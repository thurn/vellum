//! "Each opponent chooses [one word] or [the other]"
//! ([`vellum_card::JointChoice::SplitOpponents`]).
//!
//! Implements: none. The order of choices and choices on resolution belong to other modules.

use vellum_card::{Effect, Players, Prompt, Purpose};
use vellum_kernel::event::Event;

use crate::PlayerSet;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// Asks each opponent in turn order for one of the two words (see CR 101.4: "If multiple
/// players would make choices and/or take actions at the same time, the active player ... makes
/// any choices required, then the next player in turn order ... makes any choices required").
/// Each answer is told at once, so a later chooser knows it. Then `first` is carried out for those who chose
/// the first word, and `second` for the others.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    options: [&'static str; 2],
    [first, second]: [&'static Effect; 2],
) -> Result<Outcome<L>, Stop> {
    let (mut chose_first, mut chose_second) = (PlayerSet::NOBODY, PlayerSet::NOBODY);
    for player in run.in_turn_order(Players::EachOpponent).collect::<Vec<_>>() {
        let (game, resolution) = run.resolving();
        let prompt = Prompt::new(Purpose::OneOf);
        let place = choices::number_among(game, resolution, player, 0..2, prompt)?;
        if place == 0 {
            chose_first.insert(player);
        } else {
            chose_second.insert(player);
        }
        run.game().sink.note(Event::Voted {
            player,
            option: options[usize::from(place)],
        });
    }
    run.registers.chose_first = chose_first;
    run.registers.chose_second = chose_second;
    run.carry_out(first)?;
    run.carry_out(second)?;
    Ok(run.registers.outcome)
}
