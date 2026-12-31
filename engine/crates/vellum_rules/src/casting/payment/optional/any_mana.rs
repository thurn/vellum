//! "Each player may pay any amount of mana" ([`vellum_card::ChoiceEffect::JoinMana`]).
//!
//! CR 118.12 belongs to the payment module.
//!
//! Implements: none. The amount is one payment of generic mana.

use vellum_card::{ManaCost, Prompt, Purpose};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::super::super::color_for_life::payable;
use super::super::{has_left, pay_owing};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::decision::Opt;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::replacement::event::Event;

/// One mana of any type: the unit of an amount of mana.
const ONE: ManaCost = vellum_card::mana("{1}");

/// Asks `player` for an amount of mana from zero to all they can pay, and has them pay it (see
/// CR 608.2g and see CR 107.1c). The question says one payment is {1} and how many they could
/// make ([`Purpose::PayUpTo`]). One who can pay nothing, or has left the game, is not asked.
/// Where the card counts what all players pay together, `total` is what those asked before them
/// have paid. The question says it, and every player learns the answer and the new total
/// ([`Event::JoinedPayment`]). It is `None` where each player's own payment counts.
/// Returns what they paid.
#[cold]
#[inline(never)]
pub(crate) fn pay_any_mana<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    total: Option<L::Count>,
) -> Result<L::Count, Stop> {
    let (game, resolution) = run.resolving();
    if has_left(game.state, player) {
        return Ok(L::Count::ZERO);
    }
    let paying = mana::Paying::NOTHING;
    let cost = |amount: u64| u8::try_from(amount).ok().map(ManaCost::generic);
    let options = crate::casting::x_options::affordable_x_options::<L>(0, |amount| {
        cost(amount).map_or(Ok(false), |cost| {
            payable(
                game.state,
                game.table,
                player,
                cost,
                Bitboard::EMPTY,
                paying,
            )
        })
    })?;
    if options.len() < 2 {
        return Ok(L::Count::ZERO);
    }
    let amounts = || {
        options.iter().filter_map(|option| {
            if let Opt::Number(amount) = *option {
                Some(amount)
            } else {
                None
            }
        })
    };
    let most = amounts().last().map_or(0, L::Count::to_u64);
    let mut prompt = Prompt::new(Purpose::PayUpTo)
        .cost(ONE)
        .count(u16::try_from(most).unwrap_or(u16::MAX));
    if let Some(total) = total {
        prompt = prompt.joining(u16::try_from(total.to_u64()).unwrap_or(u16::MAX));
    }
    let amount = choices::number(game, resolution, player, amounts(), prompt)?;
    if amount > L::Count::ZERO {
        let cost = cost(amount.to_u64()).expect("an amount that was payable");
        pay_owing(game, resolution, player, cost, paying)?;
        game.sink.note(Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
    }
    if let Some(total) = total {
        let total = total.checked_add(amount).ok_or(Full::here())?;
        game.sink.note(Event::JoinedPayment {
            player,
            paid: amount,
            total,
        });
    }
    Ok(amount)
}
