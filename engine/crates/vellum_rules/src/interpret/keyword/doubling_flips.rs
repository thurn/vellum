//! "Flip a coin. The loser of the flip loses the stakes, the winner gains them and decides
//! whether to flip again. Double the stakes with each flip"
//! ([`KeywordEffect::DoublingFlips`](vellum_card::KeywordEffect::DoublingFlips)).
//!
//! As a [`vellum_card::Effect::Repeat`] does, it keeps nothing between passes: each question
//! pauses the resolution, and the run after replays every flip before it.
//!
//! Implements: none. It repeats a coin flip and the gaining and losing of life.

use vellum_card::{Players, Prompt, Purpose};
use vellum_kernel::layout::Number;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;

/// The question asked before each further flip, whose count is the stakes of that flip.
const REPEAT: Prompt = Prompt::new(Purpose::Repeat);

/// The controller flips and calls each coin against `opponent`, for stakes that begin at `life`
/// life. The winner of a flip decides whether there is another. A player brought to 0 life or
/// less goes on playing until the spell has resolved (see CR 704.3), so both may lose together.
#[cold]
#[inline(never)]
pub(super) fn instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    opponent: Players,
    life: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().needed_source() else {
        return Ok(Outcome::NOTHING);
    };
    let caster = run.you();
    let Some(opponent) = run.one(opponent) else {
        return Ok(Outcome::NOTHING);
    };
    let mut stakes = i64::from(life);
    loop {
        let won = crate::actions::coins::flip(run.game(), caster, source)?;
        // A stake that this layout's life total can't hold sends the game on in one whose can.
        let amount = L::Life::try_from_i64(stakes).ok_or(Stop::Full(Full::here()))?;
        // "You gain 1 life and target opponent loses 1 life", or "you lose 1 life and that
        // opponent gains 1 life".
        if won {
            crate::game::life::gain(run.game(), caster, amount)?;
            crate::game::life::lose(run.game(), opponent, amount)?;
        } else {
            crate::game::life::lose(run.game(), caster, amount)?;
            crate::game::life::gain(run.game(), opponent, amount)?;
        }
        // The stakes end where no number holds them.
        let Some(next) = stakes.checked_mul(2) else {
            break;
        };
        stakes = next;
        let decider = if won { caster } else { opponent };
        let prompt = REPEAT.count(u16::try_from(stakes).unwrap_or(u16::MAX));
        let (game, resolution) = run.resolving();
        if !choices::yes_no(game, resolution, decider, prompt, Bitboard::EMPTY)? {
            break;
        }
    }
    Ok(Outcome::NOTHING)
}
