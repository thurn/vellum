//! Optional costs that give up permanents: "you may sacrifice", "you may return a land you control
//! to its owner's hand", "you may pay {1} and sacrifice an artifact", and "sacrifice any number of
//! creatures with total power 12 or greater".
//!
//! Implements: none. The optional cost is one of CR 118.12.

use vellum_card::cost::Chosen;
use vellum_card::{CostAction, Filter, ManaCost, Measure, Objects, Prompt, Purpose};
use vellum_kernel::Number as _;

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::payment::pay_owing;
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::replacement::event::Event;
use crate::state::Zone;

/// `player` picks the permanent to sacrifice, or declines, then pays `mana`, and then the
/// permanent is sacrificed (see CR 118.12). The permanent may be tapped for that mana, but no
/// mana ability of it that would move it is activated, so the whole cost is paid (see
/// CR 118.3). One whose choice leaves the mana unpayable is not offered, and with none to
/// offer nobody is asked. With `source_only`, only the ability's source is offered, while it is
/// still the permanent the ability is from: "you may pay {3} and sacrifice it".
#[cold]
#[inline(never)]
pub(super) fn may_pay_and_sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    mana: ManaCost,
    chosen: &Chosen,
    source_only: bool,
) -> Result<Outcome<L>, Stop> {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of permanents");
    };
    let mut able = sacrificed_by(run, player, chosen);
    if source_only {
        let source = (run.resolution().entry.object())
            .filter(|&object| run.state().is_current(object))
            .map(|object| object.slot);
        able = able.filter(|slot| source == Some(slot));
    }
    let (game, resolution) = run.resolving();
    let mut offered = Bitboard::EMPTY;
    for slot in able.sorted(|slot| slot) {
        // A stack with more like tokens than the mana could take has one to spare.
        let paying = if game.state.multiplicity(slot) > u64::from(mana.mana_value()) {
            mana::Paying::NOTHING
        } else {
            mana::Paying::NOTHING.sparing(slot, slot)
        }
        .with_colorless(mana::has_colorless_symbol(&mana));
        if crate::casting::color_for_life::payable(
            game.state,
            game.table,
            player,
            mana,
            Bitboard::EMPTY,
            paying,
        )? {
            offered.insert(slot);
        }
    }
    if offered.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let prompt = (Prompt::new(Purpose::MaySacrifice).cost(mana))
        .count(u16::from(n))
        .most(u16::from(n));
    let mut list = choices::pick_options(game, offered)?;
    list.push(Opt::Done)?;
    let answer = resolution.described_by(chosen.filter, |resolution| {
        choices::pick_among(game, resolution, player, list, prompt)
    })?;
    let Opt::Object(slot) = answer else {
        return Ok(Outcome::NOTHING);
    };
    let slot = crate::zones::tokens::stack::split_one(game.state, game.sink, slot)?;
    let paying = mana::Paying::NOTHING
        .sparing(slot, slot)
        .with_colorless(mana::has_colorless_symbol(&mana));
    pay_owing(game, resolution, player, mana, paying)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    let picked = Bitboard::single(slot);
    sacrifice(run, player, chosen, picked)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, 1)?
    })
}

/// Has `player` sacrifice `picked`, which they chose to pay `chosen` with, and keeps what the rest
/// of the effect may ask of it ([`vellum_card::Objects::Sacrificed`]).
fn sacrifice<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let sacrificed = run.sacrificing(picked)?;
    let (game, resolution) = run.resolving();
    let sacrifice = (CostAction::Sacrifice, chosen);
    super::pay_while_resolving(game, resolution, sacrifice, player, picked)?;
    if let Some(sacrificed) = sacrificed {
        run.keep_sacrificed(sacrificed);
    }
    Ok(())
}

/// The permanents `player` controls that `chosen` accepts: without the ability's source where it
/// asks for others and that is still the permanent the ability is from.
fn controlled_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    let source = (run.resolution().entry.object())
        .filter(|&object| run.state().is_current(object))
        .map(|object| object.slot);
    let theirs: Bitboard<L::Slot> = (run.state().battlefield().iter().copied())
        .filter(|&slot| {
            run.state().controller(slot) == player && !(chosen.other && source == Some(slot))
        })
        .collect();
    // Asked as the resolving ability reads it, so that "an Aura attached to this creature" is
    // about its source.
    run.scene().passing(theirs, chosen.filter)
}

/// The permanents `player` may sacrifice for `chosen`: [`controlled_by`], without what "can't be
/// sacrificed", and with none of them where the ability's controller can't cause `player` to
/// sacrifice.
pub(super) fn sacrificed_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    if rule_change::cant_cause_sacrifice(run.state(), run.scene().t, player, run.you()) {
        return Bitboard::EMPTY;
    }
    let able = controlled_by(run, player, chosen);
    run.sacrificable(able)
}

/// "You may sacrifice three other nonland permanents" or "you may return a land you control to its
/// owner's hand" as the effect resolves (see CR 118.12): the player picks the permanents one at a
/// time, or declines at the first pick, and they are sacrificed or returned together. A player with too few is not asked ([CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully." With `other`, the ability's
/// source is not among them while it is still the permanent the ability is from. The outcome
/// records whether they paid, for a following "if you do", and what with. The question is about the
/// objects `about`: none, or what the payment keeps.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(in crate::casting::payment) fn may_give_up<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    action: CostAction,
    chosen: &Chosen,
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    if let (CostAction::Sacrifice, Measure::TotalPower(n)) = (action, chosen.measure) {
        return may_sacrifice_power(run, player, n, chosen, about);
    }
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of permanents");
    };
    let able = if action == CostAction::Sacrifice {
        sacrificed_by(run, player, chosen)
    } else {
        controlled_by(run, player, chosen)
    };
    let (game, resolution) = run.resolving();
    if game.state.count_objects(able) < u64::from(n) {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = Bitboard::EMPTY;
    while picked.count() < u32::from(n) {
        let left = u32::from(n) - picked.count();
        let prompt = if action == CostAction::Sacrifice {
            Prompt::new(Purpose::MaySacrifice).count(u16::from(n))
        } else {
            Prompt::new(Purpose::ReturnToHandCost)
        };
        let prompt = prompt.most(u16::try_from(left).unwrap_or(u16::MAX));
        let mut list = choices::pick_options(game, able & !picked)?;
        if picked.is_empty() {
            list.push(Opt::Done)?;
        }
        let question = Decision::options(player, DecisionKind::ChooseUpTo, list, prompt);
        let question = question.about(about);
        let answer = resolution.described_by(chosen.filter, |resolution| {
            resolution.answer(game, &question)
        })?;
        let Some(Opt::Object(slot)) = question.candidates.option(answer) else {
            return Ok(Outcome::NOTHING);
        };
        // One of a stack of like tokens, which leaves the rest to pick from.
        picked.insert(crate::zones::tokens::stack::split_one(
            game.state, game.sink, slot,
        )?);
    }
    if action == CostAction::Sacrifice {
        sacrifice(run, player, chosen, picked)?;
    } else {
        super::pay_while_resolving(game, resolution, (action, chosen), player, picked)?;
    }
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.count())?
    })
}

/// "Sacrifice any number of creatures with total power 12 or greater" as the effect resolves (see
/// CR 118.12): the player picks creatures one at a time, or declines at the first pick, may end once
/// those picked have the power `n` between them, and may pick more. They are sacrificed together, so
/// their powers are read as they are just before, and a negative one lowers the total (see [CR 107.1b]):
/// "If a calculation or comparison needs to use a negative value, it does so." A creature is offered
/// while the others left can still bring the total to `n`. A player whose creatures can't reach it is
/// not asked ([CR 118.3]): "A player can't pay a cost without having the necessary resources to pay
/// it fully." How a creature crews says nothing of what it adds here.
///
/// [CR 107.1b]: https://yawgatog.com/resources/magic-rules/#R1071b
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn may_sacrifice_power<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    n: u8,
    chosen: &Chosen,
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let able = sacrificed_by(run, player, chosen);
    let (game, resolution) = run.resolving();
    let needed = i128::from(n);
    let mut picked = Bitboard::EMPTY;
    let mut total = 0_i128;
    loop {
        let s = &*game.state;
        let power = |slot| i128::from(s.derived(slot).power.to_i64());
        let left = able & !picked;
        // The most that any creatures left can bring the total to.
        let most = left.fold(total, |sum, slot| {
            sum.saturating_add(power(slot).max(0) * i128::from(s.multiplicity(slot)))
        });
        let offered = left.filter(|slot| most + power(slot).min(0) >= needed);
        if offered.is_empty() {
            break;
        }
        let prompt = Prompt::new(Purpose::SacrificeByPower)
            .count(u16::from(n))
            .most(u16::try_from(s.count_objects(left)).unwrap_or(u16::MAX));
        let mut list = choices::pick_options(game, offered)?;
        if picked.is_empty() || total >= needed {
            list.push(Opt::Done)?;
        }
        let question = Decision::options(player, DecisionKind::ChooseUpTo, list, prompt);
        let question = question.about(about);
        let answer = resolution.described_by(chosen.filter, |resolution| {
            resolution.answer(game, &question)
        })?;
        let Some(Opt::Object(slot)) = question.candidates.option(answer) else {
            break;
        };
        total = total.saturating_add(i128::from(game.state.derived(slot).power.to_i64()));
        // One of a stack of like tokens, which leaves the rest to pick from.
        picked.insert(crate::zones::tokens::stack::split_one(
            game.state, game.sink, slot,
        )?);
    }
    if picked.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    sacrifice(run, player, chosen, picked)?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.count())?
    })
}

/// "You may sacrifice this enchantment and pay {2}{G}{G}" as the effect resolves: both or
/// neither (see [CR 118.12]). A player whose permanent is gone, or who can't pay the mana beside
/// it, is not asked ([CR 118.3]): "A player can't pay a cost without having the necessary
/// resources to pay it fully."
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
#[cold]
#[inline(never)]
pub(super) fn may_pay_and_sacrifice_this<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    mana: ManaCost,
) -> Result<Outcome<L>, Stop> {
    // What an earlier instruction looked at or chose stays what the next one reads: "If you do,
    // put one of those cards into your hand. If you don't, ...".
    let before = run.outcome();
    let declined = Outcome {
        did: false,
        ..before
    };
    let chosen = Chosen {
        zone: Zone::Battlefield,
        filter: Filter::Any,
        other: false,
        measure: Measure::Count(1),
    };
    let this = run.scene().objects(Objects::This);
    let able = sacrificed_by(run, player, &chosen) & this;
    let Some(slot) = able.sorted(|slot| slot).into_iter().next() else {
        return Ok(declined);
    };
    let (game, resolution) = run.resolving();
    let paying = mana::Paying::NOTHING
        .sparing(slot, slot)
        .with_colorless(mana::has_colorless_symbol(&mana));
    if !crate::casting::color_for_life::payable(
        game.state,
        game.table,
        player,
        mana,
        Bitboard::EMPTY,
        paying,
    )? {
        return Ok(declined);
    }
    let prompt = Prompt::new(Purpose::MayPay).cost(mana);
    if !choices::yes_no(game, resolution, player, prompt, able)? {
        return Ok(declined);
    }
    pay_owing(game, resolution, player, mana, paying)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    sacrifice(run, player, &chosen, able)?;
    Ok(Outcome {
        did: true,
        ..before
    })
}
