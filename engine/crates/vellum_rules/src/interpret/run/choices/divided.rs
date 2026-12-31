//! Damage divided as a player chooses when the instruction is followed
//! ([`vellum_card::ChoiceEffect::DealDividedDamage`]).
//!
//! Implements: none. The rule on choices made on resolution belongs to the choices module.

use vellum_card::{Amount, Objects, Players, Prompt, Purpose};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::interpret::{Outcome, Run, choices, fight};
use crate::layout::{Layout, Queue};
use crate::zones::tokens::stack::split_one;

/// "That creature deals damage equal to its power divided as its controller chooses among any
/// number of those Wolves" (see [CR 608.2d]): "If an effect divides or distributes something,
/// such as damage or counters, as a player chooses among any number of untargeted players and/or
/// objects, the player chooses the amount and division". Each token of a stack is a recipient of
/// its own. The chooser gives each recipient but the last any share of what is left, none
/// included, and the last takes the rest.
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[cold]
#[inline(never)]
pub(super) fn deal<L: Layout>(
    run: &mut Run<'_, '_, L>,
    (from, among): (Objects, Objects),
    chooser: Players,
    amount: Amount,
) -> Result<Outcome<L>, Stop> {
    let mut sources = run.permanents(from);
    let Some(source) = run.state().next_permanent(&mut sources) else {
        return Ok(Outcome::NOTHING);
    };
    let total = run.scene().amount(amount)?.to_u64();
    let mut left = u8::try_from(total).unwrap_or(u8::MAX);
    let among = run.permanents(among).slots();
    let Some(chooser) = run.chooser(chooser) else {
        return Ok(Outcome::NOTHING);
    };
    if left == 0 || among.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let mut recipients = Bitboard::EMPTY;
    for slot in among.one_per_stack().sorted(|slot| slot) {
        loop {
            let game = run.game();
            let one = split_one(game.state, game.sink, slot)?;
            recipients.insert(one);
            if one == slot {
                break;
            }
        }
    }
    let mut shares = L::Queue::<_, 8>::default();
    let mut waiting = recipients;
    while left > 0 {
        let Some(slot) = waiting
            .one_per_stack()
            .sorted(|slot| slot)
            .into_iter()
            .next()
        else {
            break;
        };
        let count = u16::try_from(run.state().each_token(waiting).count()).unwrap_or(u16::MAX);
        let share = if count == 1 {
            left
        } else {
            let prompt = Prompt::new(Purpose::DivideDamage)
                .count(count)
                .most(u16::from(left));
            let (game, resolution) = run.resolving();
            choices::share(game, resolution, chooser, left, waiting, prompt)?
        };
        waiting.remove(slot);
        left -= share;
        if share > 0 {
            let dealt =
                L::Count::try_from_u64(share.into()).ok_or_else(crate::fixed::Full::here)?;
            shares.push((run.state().object_ref(slot), dealt))?;
        }
    }
    let lost = run.sum_life_lost();
    let dealt = fight::deal_shares(run, source.into(), shares.as_slice())?;
    run.match_life_lost(lost)?;
    Ok(dealt)
}
