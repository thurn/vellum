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
use super::unless_amounts::may_pay_generic_for;
use super::{UNLESS, UNLESS_LIFE, has_left, may_pay, may_pay_life, pay_owing};
use crate::bitboard::Bitboard;
use crate::card::{Players, Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::continuous::rule_change::life_can_change;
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
use crate::zones::counters;
use vellum_card::prompt::Place;

mod evidence;
pub(super) use evidence::may_collect_evidence;
pub(crate) use evidence::{may_collect_evidence_x, may_exile_and_collect_evidence};
mod forage;
pub use forage::forage_objects;
pub(in crate::casting) mod one_of;
mod processing;
mod sacrificing;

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
        [CostPart::GenericFor(amount)] => may_pay_generic_for(run, player, *amount, cost)?,
        [CostPart::Life(n)] => may_pay_mana_and_life(game, resolution, player, cost.mana, n, none)?,
        [CostPart::PayCounters(kind, count)] => {
            return may_pay_counters(run, player, kind, count, none);
        }
        [CostPart::PayCountersFor(kind, amount)] => {
            return may_pay_counters_for(run, player, kind, *amount, none);
        }
        [CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::Exactly(n)))] => {
            return may_remove_counters(run, player, kind, n);
        }
        [part] if let Some(n) = part.evidence() => return may_collect_evidence(run, player, n),
        [part] if part.is_forage() => return forage::may_forage(run, player),
        [CostPart::OneOf(costs)] => return one_of::may_pay_either(run, player, costs),
        [CostPart::Chosen(CostAction::Tap, ref chosen)] => return may_tap(run, player, chosen),
        [
            CostPart::Chosen(
                action @ (CostAction::Sacrifice | CostAction::ReturnToHand),
                ref chosen,
            ),
        ] if cost.mana.is_zero() => {
            return may_give_up(run, player, action, chosen);
        }
        [CostPart::Chosen(CostAction::Sacrifice, ref chosen)] => {
            return sacrificing::may_pay_and_sacrifice(run, player, cost.mana, chosen);
        }
        [CostPart::Chosen(CostAction::Process, ref chosen)] => {
            return processing::may_process(run, player, chosen);
        }
        [CostPart::Chosen(action @ (CostAction::Exile | CostAction::Discard), ref chosen)] => {
            return may_pay_with_cards(run, player, cost.mana, (action, chosen));
        }
        _ => unreachable!("the load check refuses any other optional cost"),
    };
    Ok(Outcome {
        did: paid,
        ..Outcome::NOTHING
    })
}

/// "You may remove two oil counters from it" and "unless you remove two oil counters from it":
/// `player` removes `count` counters of `kind` from the ability's source, or does not. A source
/// that has left, or has too few, can't pay and its player is not asked ([CR 118.3]): "A player
/// can't pay a cost without having the necessary resources to pay it fully." The counters leave
/// together, and the outcome records whether they did.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(super) fn may_remove_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    kind: CounterKind,
    count: u8,
) -> Result<Outcome<L>, Stop> {
    let Some(source) = run.resolution().entry.object() else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    if game.state.permanent(source).is_none()
        || game.state.counters_of(source.slot, kind) < L::Count::from(count)
    {
        return Ok(Outcome::NOTHING);
    }
    let about = Bitboard::single(source.slot);
    let prompt = Prompt::remove_counters(kind, count);
    if !choices::yes_no(game, resolution, player, prompt, about)? {
        return Ok(Outcome::NOTHING);
    }
    counters::remove_from_object(game, source, kind, count.into())?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(Bitboard::EMPTY, u32::from(count))?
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
                && !(chosen.other && source == Some(slot))
                && chosen.filter.matches(s, game.table, slot, player, &words)
        })
        .collect();
    if game.state.count_objects(able) < u64::from(n) {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = Bitboard::EMPTY;
    while picked.count() < u32::from(n) {
        let left = u32::from(n) - picked.count();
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
        ..Outcome::of(picked, picked.count())?
    })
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
    let (game, resolution) = run.resolving();
    let words = resolution.words(game);
    (game.state.battlefield().iter().copied())
        .filter(|&slot| {
            let s = &*game.state;
            s.controller(slot) == player
                && !(chosen.other && source == Some(slot))
                && chosen.filter.matches(s, game.table, slot, player, &words)
        })
        .collect()
}

/// The permanents `player` may sacrifice for `chosen`: [`controlled_by`], without what "can't be
/// sacrificed".
fn sacrificed_by<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    chosen: &Chosen,
) -> Bitboard<L::Slot> {
    let able = controlled_by(run, player, chosen);
    let (game, _) = run.resolving();
    rule_change::sacrificable(game.state, game.table, able)
}

/// "You may sacrifice three other nonland permanents" or "you may return a land you control to its
/// owner's hand" as the effect resolves (see CR 118.12): the player picks the permanents one at a
/// time, or declines at the first pick, and they are sacrificed or returned together. A player with too few is not asked ([CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully." With `other`, the ability's
/// source is not among them while it is still the permanent the ability is from. The outcome
/// records whether they paid, for a following "if you do", and what with.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn may_give_up<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    action: CostAction,
    chosen: &Chosen,
) -> Result<Outcome<L>, Stop> {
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
        game.state, game.table, game.sink, action, chosen, player, picked,
    )?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.count())?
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
    if able.count() < n || !pays(picked)? {
        return Ok(false);
    }
    let mut gone = picked;
    for slot in (able & !picked).sorted(|slot| slot) {
        if gone.count() >= n {
            break;
        }
        let with = gone | Bitboard::single(slot);
        if pays(with)? {
            gone = with;
        }
    }
    Ok(gone.count() >= n)
}

/// "You may pay {4}{U}{U}{B}{B} and exile eight cards from your graveyard", or "you may exile two
/// cards from your graveyard", which asks no mana, or "you may pay {1} and discard a card", as the
/// effect resolves (see CR 118.12): one question for the whole cost, then the cards, then the mana. A player who can't pay both parts is
/// not asked (see CR 118.3). The question's count is the number of cards, and for a
/// discard its place is the graveyard. The outcome records whether they paid, for a following "if
/// you do", and the cards exiled or discarded.
#[cold]
#[inline(never)]
fn may_pay_with_cards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    mana: vellum_card::ManaCost,
    (action, chosen): (CostAction, &Chosen),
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
    if !choices::yes_no(game, resolution, player, prompt, none)? {
        return Ok(Outcome::NOTHING);
    }
    let mut picked = Bitboard::EMPTY;
    if able.count() == u32::from(n) {
        picked = able;
    }
    while picked.count() < u32::from(n) {
        let left = u32::from(n) - picked.count();
        let prompt = Prompt::new(picks).most(u16::try_from(left).unwrap_or(u16::MAX));
        let mut offered = able & !picked;
        if !free {
            let (s, t) = (&*game.state, game.table);
            for slot in offered.sorted(|slot| slot) {
                let with = picked | Bitboard::single(slot);
                if !leaves_payable(s, t, player, mana, (with, able, u32::from(n)))? {
                    offered.remove(slot);
                }
            }
        }
        picked.insert(choices::pick(game, resolution, player, offered, prompt)?);
    }
    crate::actions::discard::caused_by(game, resolution.controller(), |game| {
        crate::casting::parts::pay_with_all(
            game.state, game.table, game.sink, action, chosen, player, picked,
        )
    })?;
    if !mana.is_zero() {
        super::pay(game, resolution, player, mana)?;
    }
    Ok(Outcome {
        did: true,
        ..Outcome::of(picked, picked.count())?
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

/// A payment of as many counters of `kind` as `amount` says now, as "you may pay an amount of {E}
/// equal to that card's mana value" and "unless you pay an amount of {E} equal to its mana value"
/// ask for ([`CostPart::PayCountersFor`]). A player with fewer counters is not asked (see
/// CR 118.3). An amount of 0 is asked for too, since "it's not automatically paid"
/// (see [CR 118.5]).
///
/// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
#[cold]
#[inline(never)]
pub(super) fn may_pay_counters_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    kind: CounterKind,
    amount: Amount,
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let count = run.scene().amount(amount)?.to_u64();
    if run.state().player_counters_of(player, kind).to_u64() < count {
        return Ok(Outcome::NOTHING);
    }
    // The question keeps its count in a byte, and only a `Large` game has more counters.
    let count = u8::try_from(count).map_err(|_| Full::here())?;
    may_pay_counters(run, player, kind, count, about)
}

/// A player who can pay may remove their own counters (CR 118.12 and see CR 107.14). The question
/// is about the objects `about`: none, or what the effect that a no lets happen would act on. The
/// outcome records whether they paid, for an "if you do", an "unless" or a reflexive trigger.
#[cold]
#[inline(never)]
pub(super) fn may_pay_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: crate::ids::Seat,
    kind: CounterKind,
    count: u8,
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let (game, resolution) = run.resolving();
    if !super::super::parts::counter_payment_fits(
        game.state,
        game.table,
        player,
        kind,
        u32::from(count),
    ) || !choices::yes_no(
        game,
        resolution,
        player,
        Prompt::pay_counters(kind, count),
        about,
    )? {
        return Ok(Outcome::NOTHING);
    }
    super::super::parts::pay_player_counters(
        game.state, game.table, game.sink, player, kind, count,
    )?;
    Ok(Outcome {
        did: true,
        ..Outcome::of(Bitboard::EMPTY, u32::from(count))?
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
    let (game, resolution) = run.resolving();
    let life = game.state.player(player).life().to_i64();
    if has_left(game.state, player) || life <= 0 || !life_can_change(game.state, game.table, player)
    {
        return Ok(Outcome::NOTHING);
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
    Ok(Outcome::of_count(Bitboard::EMPTY, paid))
}

/// A player may pay any number of their own counters of `kind`, from none to all they have
/// ([CR 107.1c]): "If a rule or ability instructs a player to choose “any number,” that
/// player may choose any positive number or zero." A player with none pays 0 without being
/// asked. The outcome's count is the number paid, which the next instruction reads as
/// [`vellum_card::Amount::ThatMany`], and it records a payment of more than 0 as done. The
/// resolution keeps the number for [`vellum_card::Amount::CountersPaid`], which any later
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

/// [`vellum_card::Effect::MayPayUpTo`], [`vellum_card::Effect::MayPayAnyTimes`] and
/// [`vellum_card::Effect::MayPayBoundedX`], the payments that may be repeated or have an X. "X can't be greater than [max]" bounds the X that
/// [`may_pay_x`] offers, with the bound read now (see CR 608.2h). Where it is 0 the only
/// payment is {0}, which does nothing here, so nobody is asked.
#[cold]
#[inline(never)]
pub(crate) fn may_pay_repeated<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: vellum_card::Effect,
) -> Result<Outcome<L>, Stop> {
    if let vellum_card::Effect::MayPayUpTo { player, cost, most } = effect {
        return may_pay_up_to(run, player, cost, most);
    }
    if let vellum_card::Effect::MayPayAnyTimes { player, cost } = effect {
        return may_pay_any_times(run, player, cost.mana);
    }
    let vellum_card::Effect::MayPayBoundedX { player, cost, max } = effect else {
        unreachable!("only the repeated and bounded payments are dispatched here")
    };
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let max = run.scene().amount(*max)?.to_u64();
    if max == 0 || has_left(run.state(), player) {
        return Ok(Outcome::NOTHING);
    }
    may_pay_x(run, player, cost, max)
}

/// A player pays the mana `cost` any number of times as an effect resolves (see CR 118.12 and
/// see CR 608.2g): they are asked after each payment whether to pay again, until they say no or
/// can't pay ([CR 118.3]): "A player can't pay a cost without having the necessary resources to
/// pay it fully." The outcome's count is the number of payments, for [`Amount::ThatMany`], and
/// `did` is one or more, so that "when you pay this cost one or more times" triggers once
/// (see CR 603.12a). The load check refuses a cost of no mana, so the asking ends.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn may_pay_any_times<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    cost: vellum_card::ManaCost,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let none = Bitboard::EMPTY;
    let prompt = Prompt::new(Purpose::MayPay);
    let mut times = L::Count::ZERO;
    while may_pay(game, resolution, player, cost, prompt, none)? {
        times = times
            .checked_add(L::Count::from(1u8))
            .ok_or_else(Full::here)?;
    }
    Ok(Outcome {
        did: times > L::Count::ZERO,
        ..Outcome::of_count(none, times)
    })
}

/// `cost` repeated `times` times, or `None` if any symbol count would overflow.
fn repeated_mana_cost(cost: vellum_card::ManaCost, times: u8) -> Option<vellum_card::ManaCost> {
    if times == 0 {
        return Some(vellum_card::ManaCost::NONE);
    }
    let mut sum = vellum_card::ManaCost::NONE;
    sum.generic = cost.generic.checked_mul(times)?;
    for (slot, each) in sum.symbols.iter_mut().zip(cost.symbols) {
        *slot = each.checked_mul(times)?;
    }
    sum.x = cost.x.checked_mul(times)?;
    for (pair, count) in cost.hybrid.pairs() {
        let index = vellum_card::Hybrid::pair(pair)?;
        let total = count.checked_mul(times)?;
        sum.hybrid = sum.hybrid.with_count(index, total);
        if sum.hybrid.count(index) != total {
            return None;
        }
    }
    if cost.hybrid.has_monocolored() {
        for _ in 0..times {
            let (mono, more) = sum.hybrid.monocolored().plus(cost.hybrid.monocolored());
            sum.hybrid = sum.hybrid.with_monocolored(mono);
            sum.generic = sum.generic.checked_add(more)?;
        }
    }
    if cost.hybrid.takes_colorless() {
        sum.hybrid = sum.hybrid.with_colorless(true);
    }
    Some(sum)
}

/// A player may pay `cost` up to `most` times as an effect resolves (see CR 118.12 and see CR 608.2g).
/// A player who cannot pay `cost` even once is not asked ([CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully." Otherwise they choose a count
/// from 0 to the most they can afford (at most `most`) via [`Purpose::PayUpTo`], pay `cost`
/// that many times, and the outcome records both the count paid (for [`Amount::ThatMany`]) and
/// whether they paid one or more times (`did: times > 0`).
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(crate) fn may_pay_up_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    cost: vellum_card::ManaCost,
    most: u8,
) -> Result<Outcome<L>, Stop> {
    if most == 0 {
        return Ok(Outcome::NOTHING);
    }
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    if has_left(game.state, player) {
        return Ok(Outcome::NOTHING);
    }
    let none = Bitboard::EMPTY;
    let paying = mana::Paying::NOTHING.with_colorless(mana::has_colorless_symbol(&cost));
    let mut max_affordable = 0_u8;
    for k in 1..=most {
        let Some(total) = repeated_mana_cost(cost, k) else {
            break;
        };
        if !payable(game.state, game.table, player, total, none, paying)? {
            break;
        }
        max_affordable = k;
    }
    if max_affordable == 0 {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::PayUpTo)
        .cost(cost)
        .count(u16::from(most));
    let times = choices::number(
        game,
        resolution,
        player,
        (0..=max_affordable).map(L::Count::from),
        prompt,
    )?;
    if times > L::Count::ZERO {
        let n = u8::try_from(times.to_u64()).map_err(|_| Full::here())?;
        let total = repeated_mana_cost(cost, n).ok_or_else(Full::here)?;
        pay_owing(game, resolution, player, total, paying)?;
        game.sink.note(Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
    }
    Ok(Outcome {
        did: times > L::Count::ZERO,
        ..Outcome::of_count(none, times)
    })
}
