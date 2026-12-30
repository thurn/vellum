//! Guesses that another player makes about what the controller chose in secret.
//!
//! Implements: none. The rules on choices made on resolution belong to the parent module.

use std::ops::RangeInclusive;

use vellum_card::{Amount, ModeIx, ModePicks, Objects, Players, Prompt, Purpose};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::event::Event;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// "[Player] guesses whether the card's mana value is greater than [over]": `player` guesses
/// whether the card privately chosen by the preceding instruction has mana value greater than
/// `over`, counted now (see CR 608.2d, see CR 608.2h, see CR 202.3d, see CR 202.3e, see CR 709.4b).
/// The card stays unrevealed. When the guess is wrong, the outcome carries that hidden card so a
/// following `Condition::Did` branch can offer to cast it without revealing a right guess or a
/// declined cast.
pub(super) fn mana_value_above<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Players,
    over: Amount,
) -> Result<Outcome<L>, Stop> {
    let Some(card) = run.scene().objects(Objects::Those).sole() else {
        return Ok(Outcome::NOTHING);
    };
    let Some(guesser) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let over = run.scene().amount(over)?.to_u64();
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    let said = u16::try_from(over).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::GuessManaValue).count(said);
    // Option 0 is "Greater than `over`" and option 1 is "`over` or less".
    let guess = choices::number_among(game, resolution, guesser, [0, 1], prompt)?;
    let guessed_over = guess == 0;
    let actually_over = game.state.mana_value(game.table, card) > over;
    if guessed_over == actually_over {
        Ok(Outcome::NOTHING)
    } else {
        Ok(Outcome {
            hidden: true,
            ..Outcome::acted_on(game.state, Bitboard::single(card))
        })
    }
}

/// "Secretly choose a number between [the ends of `range`] that hasn't been chosen. If you do, an
/// opponent guesses which number you chose, then you reveal the number you chose." The controller
/// chooses as the instruction is reached (see [CR 608.2d]): "the player announces these while
/// applying the effect." Then they choose which opponent guesses where there are several. That
/// opponent guesses among the same numbers, since a number chosen before can't be the one chosen now.
///
/// Until the guess is made the number is only in the answers the resolution has recorded, and a
/// state dealt for another player draws it anew (`vellum_kernel`'s `observation::secret_numbers`).
/// Then both numbers are noted, the guess first, and the source remembers the number revealed by
/// its place in the range, as it remembers a mode ([`vellum_kernel::State::modes_chosen_before`]). With
/// none left, or nobody to guess it, there is nothing to do (see CR 609.3).
///
/// The outcome did something when the guess was wrong. Its number is the guess, and its player is
/// who guessed.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn unused_number<L: Layout>(
    run: &mut Run<'_, '_, L>,
    range: RangeInclusive<u8>,
) -> Result<Outcome<L>, Stop> {
    let you = run.you();
    let of = run.scene().subject.of;
    let before = run.state().modes_chosen_before(&of, false);
    let first = *range.start();
    let left: Vec<u8> = range
        .filter(|number| before & (1 << (number - first)) == 0)
        .collect();
    if left.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let numbers = left.iter().copied().map(L::Count::from);
    let prompt = Prompt::new(Purpose::ChooseNumber);
    let chosen = choices::number(game, resolution, you, numbers, prompt)?.to_u8_saturating();
    let Some(opponent) = choices::choose_opponent(run, you, Players::EachOpponent)? else {
        return Ok(Outcome::NOTHING);
    };
    crate::interpret::note_guess_or_pile(run)?;
    let (game, resolution) = run.resolving();
    // The prompt's `most` marks a guess of what another player chose.
    let prompt = Prompt::new(Purpose::ChooseNumber).most(1);
    let numbers = left.into_iter().map(L::Count::from);
    let guess = choices::number(game, resolution, opponent, numbers, prompt)?.to_u8_saturating();
    for (player, number) in [(opponent, guess), (you, chosen)] {
        let value = ChosenValue::Number(number);
        game.sink.note(Event::ValueChosen { player, value });
    }
    let picked = ModePicks::default().with(ModeIx::new(chosen - first));
    game.state.remember_modes_chosen(&of, picked, false)?;
    Ok(Outcome {
        did: guess != chosen,
        players: crate::PlayerSet::only(opponent),
        ..Outcome::of(Bitboard::EMPTY, u32::from(guess))?
    })
}
