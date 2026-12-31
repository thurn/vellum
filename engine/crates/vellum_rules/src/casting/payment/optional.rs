//! Costs an effect offers as it resolves, which a player may pay or decline (see CR 118.12):
//! "[A player] may [do something]. If [that player] [does, doesn't, or can't], [effect]."
//!
//! Each cost an [`vellum_card::Effect::MayPay`], an [`vellum_card::Effect::MayPayAnyCounters`]
//! or an [`vellum_card::Effect::MayPayAnyLife`] offers, by its shape.
//!
//! CR 118.12 belongs to the parent module.
//!
//! Implements: CR 107.3f

use vellum_card::{Amount, Chosen, Cost, CostAction, CostPart, CounterKind, Measure, Removed};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::super::color_for_life::payable;
use super::unless_amounts::{may_pay_generic_for, may_pay_mana_for_each};
use super::{UNLESS, UNLESS_LIFE, has_left, may_pay, may_pay_life, pay_owing};
use crate::bitboard::Bitboard;
use crate::card::{Players, Prompt, Purpose, Stop};
use crate::continuous::rule_change::life_can_fall;
use crate::decision::Opt;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret::choices;
use crate::interpret::{Outcome, Run};
use crate::layout::{Layout, Queue as _};
use crate::mana;
use crate::replacement::event::Event;
use crate::resolution::Resolution;
use vellum_card::prompt::Place;

mod any_mana;
mod counter_payments;
pub(crate) use any_mana::pay_any_mana;
use counter_payments::may_remove_counters_for;
pub(super) use counter_payments::{may_pay_counters, may_pay_counters_for, may_remove_counters};
mod evidence;
pub(super) use evidence::{may_collect_evidence, may_exile_card_types};
pub(crate) use evidence::{may_collect_evidence_x, may_exile_and_collect_evidence};
mod forage;
pub use forage::forage_objects;
pub(in crate::casting) mod one_of;
mod processing;
mod repeated;
pub(crate) use repeated::{may_pay_repeated, most_payable, pay_up_to};
mod sacrificing;
pub(super) use sacrificing::may_give_up;
mod times;
pub(crate) use times::may_give_up_times;

/// The cost an [`vellum_card::Effect::MayPay`] offers: `who` pays `cost` or does not, as the instruction is
/// reached (see CR 118.12). Mana is asked as [`Purpose::MayPay`], life alone, fixed or an amount, as
/// [`Purpose::UnlessPaysLife`], mana and life together as one question, and counters as
/// [`Prompt::pay_counters`]. A choice among a discard, a sacrifice and mana is one question
/// ([`Purpose::MayPayEither`]). A player who cannot pay is not asked (see CR 118.3), and one who
/// says yes to mana may activate mana abilities to pay (see CR 608.2g); both are the payment
/// functions'. A payer who has left the game is not asked (see CR 800.4f). The outcome records
/// whether they paid, for a following "if you do" or "when you do".
#[cold]
#[inline(never)]
pub(crate) fn may_pay_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    cost: Cost,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    if has_left(run.state(), player) {
        return Ok(Outcome::NOTHING);
    }
    let (game, resolution) = run.resolving();
    let none = Bitboard::EMPTY;
    let paid = match *cost.parts() {
        [] if cost.mana.x > 0 => return may_pay_x(run, player, cost.mana, u64::MAX),
        [] => may_pay(
            game,
            resolution,
            player,
            cost.mana,
            Prompt::new(Purpose::MayPay),
            none,
        )?,
        [CostPart::Life(n)] if cost.mana.is_zero() => may_pay_life(
            game,
            resolution,
            player,
            L::Life::from(n),
            UNLESS_LIFE,
            none,
        )?,
        // "You may pay X life, where X is its power" (see CR 119.4).
        [CostPart::LifeFor(amount)] => {
            let life = run.scene().amount(*amount)?.to_i64().max(0);
            let life = L::Life::try_from_i64(life).ok_or(Full::here())?;
            let (game, resolution) = run.resolving();
            may_pay_life(game, resolution, player, life, UNLESS_LIFE, none)?
        }
        // "You may pay {X}", where X is the mana value of the ability's target.
        [part @ (CostPart::GenericFor(_) | CostPart::ManaForEach(..))] => {
            return may_pay_counted(run, player, part, cost);
        }
        [CostPart::Life(n)] => may_pay_mana_and_life(game, resolution, player, cost.mana, n, none)?,
        [CostPart::PayCounters(kind, count)] => {
            return may_pay_counters(run, player, kind, count, none);
        }
        [CostPart::DiscardHand] if cost.mana.is_zero() => {
            let yes =
                choices::yes_no(game, resolution, player, Prompt::new(Purpose::MayPay), none)?;
            if yes {
                crate::mana::discard_hand(game.state, game.table, game.sink, player)?;
            }
            yes
        }
        [CostPart::PayCountersFor(kind, amount)] => {
            return may_pay_counters_for(run, player, kind, *amount, none);
        }
        [CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::Exactly(n)))] => {
            return may_remove_counters(run, player, kind, n);
        }
        [CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::For(amount)))] => {
            return may_remove_counters_for(run, player, kind, *amount);
        }
        [part] if let Some(n) = part.evidence() => return may_collect_evidence(run, player, n),
        [part] if part.is_forage() => return forage::may_forage(run, player),
        [CostPart::OneOf(costs)] => return one_of::may_pay_either(run, player, costs),
        [CostPart::This(CostAction::Sacrifice)] => {
            return sacrificing::may_pay_and_sacrifice_this(run, player, cost.mana);
        }
        [CostPart::Chosen(CostAction::Tap, ref chosen)] => return may_tap(run, player, chosen),
        [
            CostPart::Chosen(
                action @ (CostAction::Sacrifice | CostAction::ReturnToHand),
                ref chosen,
            ),
        ] if cost.mana.is_zero() => {
            return sacrificing::may_give_up(run, player, action, chosen, none);
        }
        [CostPart::Chosen(CostAction::Sacrifice, ref chosen)] => {
            return sacrificing::may_pay_and_sacrifice(run, player, cost.mana, chosen);
        }
        [
            CostPart::Chosen(
                CostAction::RemoveCounter(Some(kind)),
                ref chosen @ Chosen {
                    measure: Measure::Count(count),
                    ..
                },
            ),
        ] if cost.mana.is_zero() => {
            return super::remove_counters_among::may_remove(run, player, kind, count, chosen);
        }
        [CostPart::Chosen(CostAction::Process, ref chosen)] => {
            return processing::may_process(run, player, chosen);
        }
        [
            CostPart::Chosen(
                CostAction::Exile,
                ref chosen @ Chosen {
                    measure: Measure::CardTypes(n),
                    ..
                },
            ),
        ] => return may_exile_card_types(run, player, (CostAction::Exile, chosen), n),
        [CostPart::Chosen(action @ (CostAction::Exile | CostAction::Discard), ref chosen)] => {
            return may_pay_with_cards(run, player, cost.mana, (action, chosen), none);
        }
        _ => unreachable!("the load check refuses any other optional cost"),
    };
    Ok(Outcome {
        did: paid,
        ..Outcome::NOTHING
    })
}

/// "You may tap two untapped creatures and/or Treasures you control" as the effect resolves (see
/// CR 118.12): the player picks the permanents one at a time, or declines at the first pick, and
/// they are tapped together. A player with too few is not asked ([CR 118.3]): "A player can't pay
/// a cost without having the necessary resources to pay it fully." The declining option comes
/// last, as harmonize's does. The outcome records whether they were tapped, for a following "if
/// you do", and what was tapped.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_tap<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    chosen: &Chosen,
) -> Result<Outcome<L>, Stop> {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of permanents");
    };
    let source = (run.resolution().entry.object())
        .filter(|&object| run.state().is_current(object))
        .map(|object| object.slot);
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let able: Bitboard<L::Slot> = (game.state.battlefield().iter().copied())
        .filter(|&slot| {
            let s = &*game.state;
            s.controller(slot) == player
                && !s.object(slot).is_tapped()
                && !(chosen.other && source == Some(slot) && s.multiplicity(slot) <= 1)
                && chosen.filter.matches(s, game.table, slot, player, &words)
        })
        .collect();
    let others = source.filter(|_| chosen.other);
    let tokens = others.map_or_else(
        || game.state.count_objects(able),
        |source| game.state.each_other_token(able, source).count(),
    );
    if tokens < u64::from(n) {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = Bitboard::EMPTY;
    while picked.one_per_stack().count() < u32::from(n) {
        let left = u32::from(n) - picked.one_per_stack().count();
        let prompt = (Prompt::new(Purpose::TapCost).count(u16::from(n)))
            .most(u16::try_from(left).unwrap_or(u16::MAX));
        let mut list = choices::pick_options(game, able & !picked)?;
        if picked.is_empty() {
            list.push(Opt::Done)?;
        }
        let answer = resolution.described_by(chosen.filter, |resolution| {
            choices::pick_among(game, resolution, player, list, prompt)
        })?;
        let Opt::Object(slot) = answer else {
            return Ok(Outcome::NOTHING);
        };
        // One of a stack of like tokens, which leaves the rest to pick from.
        picked.insert(crate::zones::tokens::stack::split_one(
            game.state, game.sink, slot,
        )?);
    }
    crate::casting::parts::pay_with_all(
        game.state,
        game.table,
        game.sink,
        CostAction::Tap,
        chosen,
        player,
        picked,
    )?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.one_per_stack().count())?
    })
}

/// Has `player` pay a cost with `picked`, all that they chose for it, as `resolution` offers it. The
/// spell or ability that is resolving causes what they discard or sacrifice
/// ([`crate::replacement::event::Sink::moved_by`]), where the cost of casting or activating has no such cause.
pub(crate) fn pay_while_resolving<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &Resolution<'_, L>,
    (action, chosen): (CostAction, &Chosen),
    player: Seat,
    picked: Bitboard<L::Slot>,
) -> Result<(), Full> {
    crate::actions::discard::caused_by(game, resolution.controller(), |game| {
        let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
        let before = sink.paying;
        sink.paying = before | picked;
        let paid = crate::casting::parts::pay_with_all(s, t, sink, action, chosen, player, picked);
        sink.paying = before;
        paid
    })
}

/// Whether `player` can pay `mana` and give up `n` of the cards `able`, `picked` among them. A card
/// given up makes no mana for the same payment, as Simian Spirit Guide would from the hand: its mana
/// ability is activated before the costs are paid (see CR 601.2g), and it is then no longer there to
/// discard.
fn leaves_payable<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    player: crate::ids::Seat,
    mana: vellum_card::ManaCost,
    (picked, able, n): (Bitboard<L::Slot>, Bitboard<L::Slot>, u32),
) -> Result<bool, Full> {
    let paying = mana::Paying::NOTHING.with_colorless(mana::has_colorless_symbol(&mana));
    let pays = |gone| payable(s, t, player, mana, gone, paying);
    if s.unstacked(able).count() < n || !pays(picked)? {
        return Ok(false);
    }
    let mut gone = picked;
    for slot in s.unstacked(able & !picked).sorted(|slot| slot) {
        if s.unstacked(gone).count() >= n {
            break;
        }
        let with = gone | Bitboard::single(slot);
        if pays(with)? {
            gone = with;
        }
    }
    Ok(s.unstacked(gone).count() >= n)
}

/// "You may pay {4}{U}{U}{B}{B} and exile eight cards from your graveyard", or "you may exile two
/// cards from your graveyard", which asks no mana, or "you may pay {1} and discard a card", as the
/// effect resolves (see CR 118.12): one question for the whole cost, then the cards, then the mana. A player who can't pay both parts is
/// not asked (see CR 118.3). The question's count is the number of cards, and for a
/// discard its place is the graveyard. The outcome records whether they paid, for a following "if
/// you do", and the cards exiled or discarded. The question is about the objects `about`: none, or
/// what the payment keeps.
#[cold]
#[inline(never)]
fn may_pay_with_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    mana: vellum_card::ManaCost,
    (action, chosen): (CostAction, &Chosen),
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let Measure::Count(n) = chosen.measure else {
        unreachable!("the load check accepts only a number of cards");
    };
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    let none = Bitboard::EMPTY;
    let (s, t) = (&*game.state, game.table);
    // A token returned to a hand is no card to discard.
    let able: Bitboard<L::Slot> = s
        .only_cards(s.zone(crate::state::ZoneKey::Of(player, chosen.zone)))
        .filter(|slot| chosen.filter.matches(s, t, slot, player, &words));
    if !leaves_payable(s, t, player, mana, (none, able, u32::from(n)))? {
        return Ok(Outcome::NOTHING);
    }
    // Whether giving up any of them leaves the mana payable, so that each pick is free.
    let paying = mana::Paying::NOTHING.with_colorless(mana::has_colorless_symbol(&mana));
    let free = payable(s, t, player, mana, able, paying)?;
    let (picks, put) = if action == CostAction::Discard {
        (Purpose::Discard, Place::Graveyard)
    } else {
        (Purpose::ExileCost, Place::None)
    };
    let prompt = (Prompt::new(Purpose::MayPay).cost(mana))
        .count(u16::from(n))
        .places(put, Place::None);
    if !choices::yes_no(game, resolution, player, prompt, about)? {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = Bitboard::EMPTY;
    if game.state.unstacked(able).count() == u32::from(n) {
        picked = able;
    }
    while game.state.unstacked(picked).count() < u32::from(n) {
        let left = u32::from(n) - game.state.unstacked(picked).count();
        let prompt = Prompt::new(picks).most(u16::try_from(left).unwrap_or(u16::MAX));
        let mut offered = able & !picked;
        if !free {
            let (s, t) = (&*game.state, game.table);
            for slot in game.state.unstacked(offered).sorted(|slot| slot) {
                let with = picked | Bitboard::single(slot);
                if !leaves_payable(s, t, player, mana, (with, able, u32::from(n)))? {
                    offered.remove(slot);
                }
            }
        }
        picked.insert(choices::pick(game, resolution, player, offered, prompt)?);
    }
    pay_while_resolving(game, resolution, (action, chosen), player, picked)?;
    if !mana.is_zero() {
        super::pay(game, resolution, player, mana)?;
    }
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, game.state.unstacked(picked).count())?
    })
}

/// "You may pay {X}" as the effect resolves: `player` says whether to pay, and then chooses X
/// as they do ([CR 107.3f]): "If the value of X isn't defined, the controller of the spell or
/// ability chooses the value of X at the appropriate time (either as it's put on the stack or
/// as it resolves)." X is any number they can pay for (see CR 118.3), and 0 is one: paying {0}
/// is still paying (see [CR 118.5]): "Some costs are represented by {0}, or are reduced to {0}.
/// The action necessary for a player to pay such a cost is the player's acknowledgment that
/// they are paying it." The outcome's count is X, which the next instruction reads as
/// [`vellum_card::Amount::ThatMany`] and the rest of the effect as [`vellum_card::Amount::X`].
///
/// [CR 107.3f]: https://yawgatog.com/resources/magic-rules/#R1073f
/// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
#[cold]
#[inline(never)]
fn may_pay_x<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    cost: vellum_card::ManaCost,
    at_most: u64,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    let none = Bitboard::EMPTY;
    let paying = mana::Paying::NOTHING
        .with_x(true)
        .with_colorless(mana::has_colorless_symbol(&cost));
    let options = crate::casting::x_options::affordable_x_options::<L>(0, |x| {
        // A cost keeps its generic part in a byte.
        if x > at_most || u64::from(cost.x).saturating_mul(x) > u64::from(u8::MAX - cost.generic) {
            return Ok(false);
        }
        payable(game.state, game.table, player, cost.with_x(x), none, paying)
    })?;
    if options.is_empty()
        || !choices::yes_no(
            game,
            resolution,
            player,
            Prompt::new(Purpose::MayPay).cost(cost),
            none,
        )?
    {
        return Ok(Outcome::NOTHING);
    }
    let x = choices::number(
        game,
        resolution,
        player,
        options.iter().filter_map(|option| {
            if let Opt::Number(x) = *option {
                Some(x)
            } else {
                None
            }
        }),
        Prompt::new(Purpose::X),
    )?;
    pay_owing(game, resolution, player, cost.with_x(x.to_u64()), paying)?;
    game.sink
        .note(crate::replacement::event::Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
    run.keep_paid_x(x);
    Ok(Outcome {
        did: true,
        ..Outcome::of_count(none, x)
    })
}

/// A player may pay any amount of life, from none to their life total (see [CR 119.4]): "the
/// player may do so only if their life total is greater than or equal to the amount of the
/// payment". A player whose life total can't change may pay only 0 (see CR 119.8), and is not
/// asked, as one with no life to pay is not. The outcome's count is the life paid, which the
/// next instruction reads as [`vellum_card::Amount::ThatMany`], and it records a payment of
/// more than 0 as done.
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[cold]
#[inline(never)]
pub(crate) fn may_pay_any_life<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    let paid = pay_any_life(run, player)?;
    Ok(Outcome::of_count(Bitboard::EMPTY, paid))
}

/// [`may_pay_any_life`] of `player`: the life they paid, 0 where they were not asked.
pub(crate) fn pay_any_life<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
) -> Result<L::Count, Stop> {
    let (game, resolution) = run.resolving();
    let life = game.state.player(player).life().to_i64();
    if has_left(game.state, player) || life <= 0 || !life_can_fall(game.state, game.table, player) {
        return Ok(L::Count::ZERO);
    }
    let max = life.unsigned_abs();
    let paid = if let Ok(most) = u8::try_from(max)
        && most <= 128
    {
        let prompt = Prompt::pay_any_life(u16::from(most));
        let numbers = (0..=most).map(L::Count::from);
        choices::number(game, resolution, player, numbers, prompt)?
    } else {
        let most = L::Count::try_from_u64(max).ok_or(Full::here())?;
        resolution.answer_range(game, player, Prompt::pay_any_life(0), most)?
    };
    if paid > L::Count::ZERO {
        let amount = i64::try_from(paid.to_u64())
            .ok()
            .and_then(L::Life::try_from_i64)
            .ok_or(Full::here())?;
        life::pay(game, player, amount)?;
        game.sink.note(Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
    }
    Ok(paid)
}

/// A player may pay any number of their own counters of `kind`, from none to all they have
/// ([CR 107.1c]): "If a rule or ability instructs a player to choose “any number,” that
/// player may choose any positive number or zero." A player with none pays 0 without being
/// asked. The outcome's count is the number paid, which the next instruction reads as
/// [`vellum_card::Amount::ThatMany`], and it records a payment of more than 0 as done. The
/// resolution keeps the number for [`vellum_card::PaidAmount::CountersPaid`], which any later
/// instruction reads.
///
/// [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c
#[cold]
#[inline(never)]
pub(crate) fn may_pay_any_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    kind: CounterKind,
) -> Result<Outcome<L>, Stop> {
    // "The amount paid this way" is 0 unless this payment comes to more.
    run.keep_counters_paid(L::Count::from(0_u8));
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let available = game.state.player_counters_of(player, kind);
    if available.is_zero() {
        return Ok(Outcome::NOTHING);
    }
    let max = available.to_u64();
    let paid = if let Ok(most) = u8::try_from(max)
        && most <= 128
    {
        let prompt = Prompt::pay_any_counters(kind, u16::from(most));
        choices::number(
            game,
            resolution,
            player,
            (0..=most).map(L::Count::from),
            prompt,
        )?
    } else {
        let prompt = Prompt::pay_any_counters(kind, 0);
        resolution.answer_range(game, player, prompt, available)?
    };
    if paid > game.state.player_counters_of(player, kind) {
        return Err(Full::here().into());
    }
    super::super::parts::pay_player_counter_count(
        game.state, game.table, game.sink, player, kind, paid,
    )?;
    run.keep_counters_paid(paid);
    Ok(Outcome::of_count(Bitboard::EMPTY, paid))
}

/// `player` pays `mana` and `life` life together, or does not, as an [`Effect::Unless`] offers
/// ([CR 118.12a]): one question with both, asked only when both can be paid ([CR 118.3]): "A
/// player can't pay a cost without having the necessary resources to pay it fully." Ward's
/// "Ward—{2}, Pay 2 life." Returns whether they paid.
///
/// [CR 118.12a]: https://yawgatog.com/resources/magic-rules/#R11812a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_pay_mana_and_life<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    mana: vellum_card::ManaCost,
    life: u8,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let amount = L::Life::from(life);
    let none = Bitboard::EMPTY;
    let prompt = UNLESS.cost(mana).count(life.into());
    // The mana abilities leave the life the player pays with the mana (see CR 119.4).
    let paying = mana::Paying::NOTHING
        .owing(life.into())
        .with_colorless(mana::has_colorless_symbol(&mana));
    if !life::can_pay_total(game.state, game.table, player, amount)
        || !payable(game.state, game.table, player, mana, none, paying)?
        || !choices::yes_no(game, resolution, player, prompt, about)?
    {
        return Ok(false);
    }
    pay_owing(game, resolution, player, mana, paying)?;
    life::pay(game, player, amount)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(true)
}

/// [`CostPart::GenericFor`] or [`CostPart::ManaForEach`] of an [`vellum_card::Effect::MayPay`].
/// The objects chosen just before it stay what the next instruction reads, since a price is counted
/// from them: "pay {U} for each creature chosen this way. If the player does, untap those
/// creatures". A price for each of no chosen objects is no payment, so nobody is asked (see
/// [CR 118.12]).
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
#[cold]
#[inline(never)]
fn may_pay_counted<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    part: CostPart,
    cost: Cost,
) -> Result<Outcome<L>, Stop> {
    let chosen = run.outcome();
    let for_each = matches!(
        part,
        CostPart::GenericFor(Amount::Times(_, Amount::ThatMany))
            | CostPart::ManaForEach(_, Amount::ThatMany)
    );
    if for_each && chosen.objects.is_empty() {
        return Ok(Outcome::NOTHING);
    }
    let did = if let CostPart::ManaForEach(color, amount) = part {
        may_pay_mana_for_each(run, player, color, *amount)?
    } else if let CostPart::GenericFor(amount) = part {
        may_pay_generic_for(run, player, *amount, cost)?
    } else {
        false
    };
    Ok(Outcome { did, ..chosen })
}
