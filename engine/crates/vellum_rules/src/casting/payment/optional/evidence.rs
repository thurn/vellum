//! Collecting evidence as an effect resolves (see CR 701.59a): for a number the instruction
//! names, for an X the player chooses, and together with exiling a card.
//!
//! What they cost (see CR 118.12 and see CR 701.59) belongs to other modules.
//!
//! Implements: none. It asks for what those modules' rules say.

use vellum_card::{CostPart, Objects};
use vellum_kernel::UnsignedNumber as _;

use super::has_left;
use crate::bitboard::Bitboard;
use crate::card::{Players, Prompt, Purpose, Stop};
use crate::casting::parts::{Total, total_options, total_payable};
use crate::decision::Opt;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::Layout;
use crate::replacement::event::Reason;
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};

/// "You may collect evidence N" as the effect resolves (see CR 701.59a): the player picks
/// cards of their graveyard until they reach N, or picks none to decline. A player whose
/// graveyard can't reach N is not asked (see CR 701.59b). The outcome records whether
/// evidence was collected, for a following "if you do" or "when you do", and the cards
/// exiled.
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_collect_evidence<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    n: u8,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let able = graveyard_cards(game, player);
    if !total_payable(game.state, game.table, able, Total::ManaValue(n)) {
        return Ok(Outcome::NOTHING);
    }
    let picked = pick_evidence(game, resolution, player, n, able)?;
    if picked.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    exile_evidence(game, player, n, picked)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.count())?
    })
}

/// "You may collect evidence X": yes or no, then X, from 0 to the total mana value of the
/// player's graveyard ([CR 107.3f]): "If the value of X isn't defined, the controller of the
/// spell or ability chooses the value of X at the appropriate time (either as it's put on the
/// stack or as it resolves)." Then the cards, as for a fixed number. The outcome's count is X,
/// not what the cards come to, and it was done even for 0.
///
/// [CR 107.3f]: https://yawgatog.com/resources/magic-rules/#R1073f
#[cold]
#[inline(never)]
pub(crate) fn may_collect_evidence_x<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    if has_left(run.state(), player) {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::MayPay);
    if !choices::yes_no(game, resolution, player, prompt, Bitboard::EMPTY)? {
        return Ok(Outcome::NOTHING);
    }
    let able = graveyard_cards(game, player);
    let total = able.fold(0u64, |total, slot| {
        total.saturating_add(game.state.mana_value(game.table, slot))
    });
    let max = u8::try_from(total).unwrap_or(u8::MAX);
    let prompt = Prompt::new(Purpose::X);
    let x = if max <= 128 {
        choices::number(
            game,
            resolution,
            player,
            (0..=max).map(L::Count::from),
            prompt,
        )?
    } else {
        resolution.answer_range(game, player, prompt, L::Count::from(max))?
    };
    let n = u8::try_from(x.to_u64()).unwrap_or(max).min(max);
    let picked = if n == 0 {
        Bitboard::EMPTY
    } else {
        pick_evidence(game, resolution, player, n, able)?
    };
    if n > 0 && picked.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    exile_evidence(game, player, n, picked)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of_count(picked, L::Count::from(n))
    })
}

/// "You may exile it and collect evidence N": both or neither. Nothing is asked once the card
/// is no longer in the graveyard as the object the ability is about (see CR 400.7), or while
/// the other cards of the controller's graveyard can't reach N (see CR 701.59b). The first
/// pick of the evidence offers the end, which declines. The card is exiled first, then the
/// evidence, and the outcome is the card.
#[cold]
#[inline(never)]
pub(crate) fn may_exile_and_collect_evidence<L: Layout>(
    run: &mut Run<'_, '_, L>,
    card: Objects,
    n: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(Players::You) else {
        return Ok(Outcome::NOTHING);
    };
    if has_left(run.state(), player) {
        return Ok(Outcome::NOTHING);
    }
    let card = run.scene().objects(card);
    let (game, resolution) = run.resolving();
    // A token that died has ceased to exist, and a commander may have left for the command
    // zone: neither has a card in a graveyard.
    let in_graveyard = card.fold(Bitboard::EMPTY, |mut found, slot| {
        if game.state.card_behind(slot).is_some()
            && game.state.object(slot).zone() == Zone::Graveyard
        {
            found.insert(slot);
        }
        found
    });
    if in_graveyard.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let able = graveyard_cards(game, player) & !in_graveyard;
    if !total_payable(game.state, game.table, able, Total::ManaValue(n)) {
        return Ok(Outcome::NOTHING);
    }
    let picked = pick_evidence(game, resolution, player, n, able)?;
    if picked.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    crate::zones::move_all_by(game, player, in_graveyard, Zone::Exile, Reason::Exile)?;
    exile_evidence(game, player, n, picked)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(in_graveyard, in_graveyard.count())?
    })
}

fn graveyard_cards<L: Layout>(game: &Game<'_, L>, player: Seat) -> Bitboard<L::Slot> {
    game.state
        .zone(ZoneKey::Of(player, Zone::Graveyard))
        .filter(|slot| game.state.card_behind(slot).is_some())
}

/// The cards of `able`, in `player`'s graveyard, that they pick one at a time, bottom up,
/// until they reach `n`. The first pick offers the end, which picks none, and once some card
/// is picked the end comes back only when the cards reach `n`.
fn pick_evidence<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    n: u8,
    able: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Stop> {
    let prompt = Prompt::new(Purpose::ExileCost).count(u16::from(n));
    let mut picked = Bitboard::EMPTY;
    loop {
        let graveyard = game.state.graveyard(player);
        let start = graveyard
            .iter()
            .rposition(|&slot| picked.contains(slot))
            .map_or(0, |last| last + 1);
        let list = total_options(
            game.state,
            game.table,
            Total::ManaValue(n),
            &graveyard[start..],
            able & !picked,
            picked,
            picked.is_empty(),
        )?;
        let Opt::Object(slot) = choices::pick_among(game, resolution, player, list, prompt)? else {
            return Ok(picked);
        };
        picked.insert(slot);
    }
}

/// Exiles `picked` as the evidence collected, `n` of it asked for.
fn exile_evidence<L: Layout>(
    game: &mut Game<'_, L>,
    player: Seat,
    n: u8,
    picked: Bitboard<L::Slot>,
) -> Result<(), Stop> {
    let CostPart::Chosen(action, chosen) = vellum_card::Cost::collect_evidence(n).parts()[0] else {
        unreachable!("collecting evidence exiles chosen cards");
    };
    crate::casting::parts::pay_with_all(
        game.state, game.table, game.sink, action, &chosen, player, picked,
    )?;
    Ok(())
}
