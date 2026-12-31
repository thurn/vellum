//! Costs (see [CR 118](https://yawgatog.com/resources/magic-rules/#R118)) paid while a spell or
//! ability resolves ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "The
//! action [do something] is a cost, paid when the spell or ability resolves."
//!
//! Implements: CR 107.1c, CR 118.12
//!
//! The cost of a spell or an ability is paid as it is cast or activated, by the engine's
//! casting steps. What is here is the cost an effect names ([`Effect::Unless`]), which a
//! player pays or declines in the middle of a resolution: mana ([`may_pay`]), life
//! ([`may_pay_life`]), the discard of a card ([`may_discard`]), or waterbending
//! ([`waterbend::may_pay`]).

use vellum_card::{
    Amount, Chosen, Cost, CostAction, CostPart, CounterKind, Effect, Filter, LibraryPosition,
    Measure, Objects, Place, Types,
};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::actions::discard;
use crate::bitboard::Bitboard;
use crate::card::{Flow, ManaCost, Part, Players, Prompt, Purpose, Stop};
use crate::continuous::rule_change::{as_paid, color_as};
use crate::decision::{OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret::{Run, choices, no_primitive};
use crate::layout::{Layout, Queue, index};
use crate::mana;
use crate::profile::Payment;
use crate::replacement::event::Event;
use crate::resolution::Resolution;
use crate::state::{Zone, ZoneKey};

use super::color_for_life::payable;
use super::waterbend;
use vellum_kernel::layout::PaymentCost;

mod apart;
pub(crate) use apart::{pay_apart, payable_apart};
mod counter_unless;
pub(crate) use counter_unless::counter_unless_paid;
mod discards;
mod either;
mod graveyard;
mod optional;
pub(crate) use optional::{most_payable, pay_up_to};
mod or_sacrifice;
pub(crate) use or_sacrifice::{pay_mana_cost_or_sacrifice, pay_reduced_mana_cost_or_sacrifice};
mod put_on_top;
mod remove_counter;
mod remove_counters_among;
mod sac_life_draw;
use discards::discards_of;
mod together;
mod unless_amounts;
pub(crate) use either::{each_may_pay, give_up, lose_life_unless_each};
pub use optional::forage_objects;
use optional::may_pay_mana_and_life;
pub use optional::one_of::offered_costs;
pub(crate) use optional::{
    may_collect_evidence_x, may_exile_and_collect_evidence, may_give_up_times,
};
pub(crate) use optional::{
    may_pay_any_counters, may_pay_any_life, may_pay_instruction, may_pay_repeated, pay_any_life,
    pay_any_mana, pay_while_resolving,
};
pub(crate) use together::{Given, choose_consequence};
use together::{unless_blights, unless_sacrifices};
pub(crate) use unless_amounts::may_pay_spell_cost;
use unless_amounts::{unless_counters, unless_generic, unless_life_for};

/// Whether `player` has left the game, so that a cost they would pay is not paid (see
/// [CR 800.4f]): "If an object requires a player who has left the game to pay a cost or choose
/// whether to pay a cost, that cost is not paid." Always false in `Small`.
///
/// [CR 800.4f]: https://yawgatog.com/resources/magic-rules/#R8004f
#[inline]
fn has_left<L: Layout>(s: &crate::state::State<L>, player: Seat) -> bool {
    s.has_departures() && !s.players().contains(player)
}

/// How many times over, up to `limit`, `player` could pay `cost` at once, as for "pay {2} for
/// each of those creatures" ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)):
/// "A player can't pay a cost without having the necessary resources to pay it fully."
#[cold]
#[inline(never)]
pub(crate) fn most_times<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    player: Seat,
    cost: ManaCost,
    limit: u32,
) -> Result<u32, Full> {
    let mut total = ManaCost::NONE;
    for times in 0..limit {
        total = total.plus(cost);
        let paying = mana::Paying::NOTHING.or_colorless(t, &total);
        if !payable(s, t, player, total, Bitboard::EMPTY, paying)? {
            return Ok(times);
        }
    }
    Ok(limit)
}

/// `player` pays `cost` or does not, as an effect offers
/// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "[A player] may [do
/// something]. If [that player] [does, doesn't, or can't], [effect]." They are asked
/// `prompt`, a yes or no about the cost, and pay on a yes. A player who cannot pay is not
/// asked ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay
/// a cost without having the necessary resources to pay it fully." Returns whether they
/// paid.
///
/// See [CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g): "If an effect gives a
/// player the option to pay mana, they may activate mana abilities before taking that
/// action."
pub fn may_pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let paying = mana::Paying::NOTHING;
    may_pay_for(game, resolution, player, cost, prompt, about, paying)
}

/// [`may_pay`] for `paying`, which says whether the cost the effect asks for has {X} in it.
fn may_pay_for<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> Result<bool, Stop> {
    Ok(may_pay_spent(game, resolution, player, cost, prompt, about, paying)?.is_some())
}

/// [`may_pay`] for `paying`, returning how much of each kind of mana was spent if the player
/// paid, or `None` if they declined or could not pay.
pub(crate) fn may_pay_spent<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> Result<Option<[L::Mana; mana::KINDS]>, Stop> {
    let paying = paying.or_colorless(game.table, &cost);
    let none = Bitboard::EMPTY;
    if has_left(game.state, player)
        || !payable(game.state, game.table, player, cost, none, paying)?
        || !choices::yes_no(game, resolution, player, prompt.cost(cost), about)?
    {
        return Ok(None);
    }
    let spent = pay_owing(game, resolution, player, cost, paying)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(Some(spent))
}

/// `player` pays `amount` life or does not, as an effect offers (CR 118.12). They are asked
/// `prompt` with the amount, about the objects `about` (none, or the card the effect a no lets
/// happen would move), and pay on a yes. A player who cannot pay is not asked
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a cost
/// without having the necessary resources to pay it fully." Paying life is losing it
/// (see [CR 119.4](https://yawgatog.com/resources/magic-rules/#R1194)): "If a player pays life, the
/// payment is subtracted from their life total; in other words, the player loses that much
/// life." It is not damage. Returns whether they paid.
#[cold]
#[inline(never)]
pub(crate) fn may_pay_life<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    amount: L::Life,
    prompt: Prompt,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let count = u16::try_from(amount.to_i64()).map_err(|_| crate::fixed::Full::here())?;
    if has_left(game.state, player)
        || !life::can_pay_total(game.state, game.table, player, amount)
        || !choices::yes_no(game, resolution, player, prompt.count(count), about)?
    {
        return Ok(false);
    }
    life::pay(game, player, amount)?;
    game.sink.note(Event::ResolutionPayment {
        player,
        item: resolution.entry.clone(),
    });
    Ok(true)
}

/// Whether to pay life so that an [`Effect::Unless`] does not happen.
pub(crate) const UNLESS_LIFE: Prompt = Prompt::new(Purpose::UnlessPaysLife);

/// `player` pays the mana cost `cost`, which they can pay, under the profile's payment rules
/// (§10): by hand, one source tapped or one floating mana spent with each answer until
/// nothing is left to pay, or else by one of the whole payments the engine worked out.
///
/// The mana abilities they activate for it are their own doing, inside the resolution that
/// asks (see [CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a): "A player may
/// activate an activated mana ability ... whenever a rule or effect asks for a mana payment,
/// even if it's in the middle of casting or resolving a spell or activating or resolving an
/// ability."), and name the spell or ability resolving as what they pay for.
pub fn pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
) -> Flow {
    pay_owing(game, resolution, player, cost, mana::Paying::NOTHING)?;
    Ok(())
}

/// [`pay`] for `paying`, which says how much life the player still pays once the mana is, and
/// whether the cost the effect asks for has {X} in it. Returns how much of each kind of mana
/// was spent.
fn pay_owing<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    paying: mana::Paying<L>,
) -> Result<[L::Mana; mana::KINDS], Stop> {
    let paying = paying.or_colorless(game.table, &cost);
    let asked = cost;
    let cost = super::color_for_life::choose(game, resolution, player, asked, paying)?;
    if cost.is_zero() && !asked.is_zero() {
        return Ok([L::Mana::ZERO; mana::KINDS]);
    }
    let (none, mana) = (Bitboard::EMPTY, Prompt::new(Purpose::Mana));
    if super::outlets::beside_plans(game.state, game.table, player) {
        return super::outlets::pay_resolving(
            game,
            resolution,
            player,
            cost.map_generic(L::Mana::from)
                .try_map_symbols()
                .expect("printed symbols fit"),
            paying,
        );
    }
    if game.state.profile().payment == Payment::Manual {
        let mut remaining = cost;
        let mut spent = [L::Mana::ZERO; mana::KINDS];
        while !remaining.is_zero() {
            let matched = as_paid(game.state, game.table, player, remaining)?;
            let options = mana::ManualOption::<L>::into_opts(mana::manual_options(
                game.state, game.table, player, matched, none, paying,
            )?);
            let (options, step) = (options.as_slice(), mana.cost(remaining));
            let option = choices::pay(game, resolution, player, options, step)?;
            let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
            let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
            sink.enter_action(player);
            let left = mana::manual_pay(s, t, sink, player, matched, option, paying);
            sink.leave();
            let (unpaid, color) = left?;
            if let Some(color) = color {
                spent[color.index()] = spent[color.index()]
                    .checked_add(L::Mana::ONE)
                    .ok_or(crate::fixed::Full::here())?;
            }
            remaining = crate::continuous::rule_change::unpaid(remaining, matched, unpaid);
        }
        return Ok(spent);
    }
    let greedy = game.state.profile().payment == Payment::Greedy;
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    let printed = cost;
    let as_payment = |cost: ManaCost| -> PaymentCost<L> {
        (cost.map_generic(L::Mana::from).try_map_symbols()).expect("printed symbols fit")
    };
    let mut cost = as_payment(printed);
    let mut find =
        |cost: PaymentCost<L>| mana::plans(s, t, sink, player, cost, none, greedy, paying);
    let plans = if let Some(plans) = color_as::plans(s, t, player, &mut cost, paying, &mut find) {
        plans?
    } else {
        cost = as_payment(as_paid(s, t, player, printed)?);
        mana::plans_matching(s, t, player, &mut cost, none, paying, find)?
    };
    let mut opts: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for i in 0..plans.len() {
        opts.push(Opt::Plan(index::<L>(i)))?;
    }
    let plan = mana.cost(printed).part(Part::Plan);
    let Opt::Plan(i) = choices::pay(game, resolution, player, opts.as_slice(), plan)? else {
        unreachable!("a plan");
    };
    let plan = plans.get(i.into()).expect("an offered plan");
    let (s, t, sink) = (&mut *game.state, game.table, &mut *game.sink);
    sink.enter_action(player);
    let paid = mana::pay(s, t, sink, player, cost, none, plan, paying);
    sink.leave();
    Ok(paid?)
}

/// `player` discards one of `cards`, cards in their hand, or does not, as an effect offers
/// ([CR 118.12](https://yawgatog.com/resources/magic-rules/#R11812)): "The action [do
/// something] is a cost, paid when the spell or ability resolves." Returns whether they
/// discarded ([`may_choose_discard`] says how they are asked).
pub fn may_discard<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<bool, Stop> {
    let Some(card) = may_choose_discard(game, resolution, player, cards, prompt)? else {
        return Ok(false);
    };
    discard::as_cost(game, Bitboard::single(card), |game| {
        discard::discard_chosen(game, resolution, player, card)
    })?;
    Ok(true)
}

/// The one of `cards`, cards in their hand, that `player` chooses to discard, or none, before
/// it is discarded. They are asked `prompt`, a yes or no about the cards, and on a yes choose
/// which (see [CR 701.9b](https://yawgatog.com/resources/magic-rules/#R7019b)). With no such
/// card they cannot pay and are not asked
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)).
fn may_choose_discard<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cards: Bitboard<L::Slot>,
    prompt: Prompt,
) -> Result<Option<L::Slot>, Stop> {
    if cards.is_empty() || !choices::yes_no(game, resolution, player, prompt, cards)? {
        return Ok(None);
    }
    discard::choose_one_of(game, resolution, player, cards).map(Some)
}

/// Whether to pay so that an [`Effect::Unless`] does not happen.
pub(crate) const UNLESS: Prompt = Prompt::new(Purpose::UnlessPays);

/// [`Effect::Unless`]: "[Effect] unless [player] pays [cost]"
/// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "This means the same
/// thing as '[A player may do something else]. If [that player doesn't], [do something].'"
/// With no such player, no one pays. The outcome is the effect's, or nothing when the cost
/// was paid, except for whether it was done: "If they do" after it asks whether the cost was
/// paid ([`vellum_card::Condition::Did`]).
///
/// The cost is a sacrifice or life, mana, life, mana and life together, generic mana or life for an amount that is
/// read now, one of two amounts of mana, milling, some of the player's own counters, the discard of one or more cards, the sacrifice
/// of one or more permanents, tapping permanents, the discard of the whole hand, a discard of cards at
/// random, a card put from the hand on top of the library, or waterbending ([`Cost::waterbends`]). A filter describes what a player can discard,
/// sacrifice or tap.
pub(crate) fn unless_instruction<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Players,
    cost: Cost,
) -> Flow {
    let paid = offer_unless(run, effect, player, cost)?;
    run.carry_out_or_nothing((!paid).then_some(effect))?;
    run.paid_instead(paid);
    Ok(())
}

/// Offers `player` the cost that keeps `effect` from happening, and returns whether they paid.
#[allow(clippy::too_many_lines, reason = "one arm per kind of cost")]
fn offer_unless<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Players,
    cost: Cost,
) -> Result<bool, Stop> {
    let paid = match (run.one(player), cost.parts()) {
        (None, _) => false,
        (Some(player), _) if has_left(run.state(), player) => false,
        (Some(player), []) if cost.mana.x > 0 => {
            let x = run.scene().amount(Amount::X)?.to_u64();
            unless_generic(
                run,
                effect,
                player,
                u64::from(cost.mana.x).saturating_mul(x),
                cost,
            )?
        }
        (Some(player), []) => {
            let about = unless_about(run, effect);
            let (game, resolution) = run.resolving();
            may_pay(game, resolution, player, cost.mana, UNLESS, about)?
        }
        // "Unless you pay its mana cost", of the object with the ability.
        (Some(player), [CostPart::ItsManaCost]) => {
            unless_amounts::unless_its_mana_cost(run, effect, player)?
        }
        (Some(player), [CostPart::GenericFor(amount)]) => {
            let more = run.scene().amount(**amount)?.to_u64();
            unless_generic(run, effect, player, more, cost)?
        }
        // "Unless you pay {G} for each wind counter on it."
        (Some(player), [CostPart::ManaForEach(color, amount)]) => {
            unless_amounts::unless_mana_for_each(run, effect, player, *color, **amount)?
        }
        (Some(player), [CostPart::LifeFor(amount)]) => {
            unless_life_for(run, effect, player, **amount)?
        }
        (Some(player), [CostPart::Life(n)]) if cost.mana.is_zero() => {
            let (prompt, about) = unless_life_about(run, effect);
            let (game, resolution) = run.resolving();
            may_pay_life(game, resolution, player, L::Life::from(*n), prompt, about)?
        }
        (Some(player), [CostPart::Life(n)]) => {
            let about = unless_about(run, effect);
            let (game, resolution) = run.resolving();
            may_pay_mana_and_life(game, resolution, player, cost.mana, *n, about)?
        }
        // "Unless you pay {E}{E}", "pay an amount of {E}" or "remove two oil counters from it".
        (Some(player), [part]) if unless_amounts::of_counters(part) => {
            unless_counters(run, effect, player, part)?
        }
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        filter,
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ) if cost.mana.is_zero() => {
            let card = choose_unless_discards(run, effect, player, *filter, Bitboard::EMPTY)?;
            if let Some(card) = card {
                let (game, resolution) = run.resolving();
                discard::as_cost(game, Bitboard::single(card), |game| {
                    discard::discard_chosen(game, resolution, player, card)
                })?;
            }
            card.is_some()
        }
        // "Unless you discard two cards".
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::Discard,
                    Chosen {
                        zone: Zone::Hand,
                        filter,
                        other: false,
                        measure: Measure::Count(n @ 2..),
                    },
                ),
            ],
        ) if cost.mana.is_zero() => discards::unless_several(run, player, *filter, *n)?,
        // "Unless they put a card from their hand on top of their library."
        (Some(player), [CostPart::Chosen(CostAction::PutOnTop, chosen)]) if cost.mana.is_zero() => {
            put_on_top::may_put_on_top(run, player, chosen)?
        }
        // "Unless its controller discards their hand."
        (Some(player), [CostPart::DiscardHand]) if cost.mana.is_zero() => {
            discards::unless_hand(run, effect, player)?
        }
        // "Unless you exile the top creature card of your graveyard."
        (Some(player), [part @ CostPart::ExileTopOfGraveyard { .. }]) if cost.mana.is_zero() => {
            graveyard::unless_exiled_top(run, player, part)?
        }
        // "Unless you exile a card from your graveyard."
        (Some(player), [CostPart::Chosen(CostAction::Exile, chosen)])
            if cost.mana.is_zero() && matches!(chosen.measure, Measure::Count(1)) =>
        {
            let about = unless_about(run, effect);
            graveyard::unless_exiled_one(run, player, chosen, about)?
        }
        // "Ward—Discard a card at random."
        (Some(seat), [CostPart::DiscardAtRandom(n)]) if cost.mana.is_zero() => {
            unless_discards_at_random(run, seat, player, *n)?
        }
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter,
                        other: false,
                        measure: Measure::Count(n),
                    },
                ),
            ],
        ) if cost.mana.is_zero() && *n > 0 => unless_sacrifices(run, player, *filter, *n)?,
        // "Unless you sacrifice any number of creatures with total power 12 or greater".
        (Some(player), [CostPart::Chosen(CostAction::Sacrifice, chosen)])
            if cost.mana.is_zero() && matches!(chosen.measure, Measure::TotalPower(_)) =>
        {
            let about = unless_about(run, effect);
            optional::may_give_up(run, player, CostAction::Sacrifice, chosen, about)?.did
        }
        // "Unless you tap an untapped permanent you control".
        (Some(player), [CostPart::Chosen(CostAction::Tap, chosen)]) if cost.mana.is_zero() => {
            optional::may_tap(run, player, chosen)?.did
        }
        // "Unless you remove a counter from a permanent you control."
        (Some(player), [CostPart::Chosen(CostAction::RemoveCounter(None), chosen)])
            if cost.mana.is_zero() =>
        {
            remove_counter::may_remove_one(run, player, chosen)?
        }
        // "Unless that player sacrifices a creature of their choice or pays 3 life."
        (Some(player), _) if let Some((ways, _)) = cost.sacrifice_or_life() => {
            optional::one_of::may_pay_either(run, player, ways)?.did
        }
        // "Unless that player pays {1} or 1 life."
        (Some(player), [CostPart::OneOf(ways)]) if cost.life_or_mana().is_some() => {
            optional::one_of::may_pay_either(run, player, ways)?.did
        }
        // "Ward—Discard a card or pay {2}", and "unless they pay {B} or {3}".
        (Some(player), [CostPart::OneOf(ways)])
            if cost.discard_or_mana().is_some() || cost.mana_choice().is_some() =>
        {
            optional::one_of::may_pay_either(run, player, ways)?.did
        }
        // "Unless you mill two cards".
        (Some(player), [CostPart::Mill(n)]) if cost.mana.is_zero() => {
            unless_amounts::unless_mills(run, player, *n)?
        }
        // "Ward—Get five poison counters."
        (Some(player), [CostPart::GetPoison(n)]) if cost.mana.is_zero() => {
            unless_amounts::unless_poison(run, effect, player, *n)?
        }
        // "Unless they sacrifice a nonland permanent of their choice or discard a card."
        (Some(player), [CostPart::OneOf(alternatives)]) if cost.mana.is_zero() => {
            either::unless_either(run, effect, player, alternatives)?
        }
        // "Ward—Blight 2."
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::PutCounters(CounterKind::MinusOne, n),
                    Chosen {
                        zone: Zone::Battlefield,
                        filter: Filter::Types(Types::CREATURE),
                        other: false,
                        measure: Measure::Count(1),
                    },
                ),
            ],
        ) if cost.mana.is_zero() && *n > 0 => unless_blights(run, player, *n)?,
        // "Ward—Collect evidence 4": the payer picks the cards, or ends at the first pick.
        (Some(player), [part])
            if cost.mana.is_zero()
                && let Some(n) = part.evidence() =>
        {
            optional::may_collect_evidence(run, player, n)?.did
        }
        // "Unless you waterbend {2}" and "Ward—Waterbend {4}".
        (Some(player), _) if cost.waterbends().is_some() => {
            let about = unless_about(run, effect);
            let (game, resolution) = run.resolving();
            waterbend::may_pay(game, resolution, player, cost.mana, UNLESS, about)?
        }
        // "Unless you sacrifice N creatures, pay M life, and have target opponent draw K cards."
        (
            Some(player),
            [
                CostPart::Chosen(
                    CostAction::Sacrifice,
                    Chosen {
                        zone: Zone::Battlefield,
                        filter,
                        other: false,
                        measure: Measure::Count(sac),
                    },
                ),
                CostPart::Life(life_cost),
                CostPart::TargetOpponentDraws(draw_count),
            ],
        ) if cost.mana.is_zero() && *sac > 0 => sac_life_draw::unless_sac_life_draw(
            run,
            player,
            *filter,
            *sac,
            *life_cost,
            *draw_count,
        )?,
        _ => no_primitive(&cost),
    };
    Ok(paid)
}

/// The instruction of an [`Effect::Unless`] or an [`Effect::UnlessAny`].
pub(crate) fn unless<L: Layout>(run: &mut Run<'_, '_, L>, instruction: &'static Effect) -> Flow {
    if let Effect::UnlessAny {
        effect,
        players,
        cost,
    } = *instruction
    {
        return unless_any(run, effect, players, cost);
    }
    let Effect::Unless {
        effect,
        player,
        cost,
    } = *instruction
    else {
        unreachable!("an unless instruction");
    };
    unless_instruction(run, effect, player, cost)
}

/// Whether any of `players` might pay `cost` to an [`Effect::UnlessAny`]. Only a cost of life
/// alone is judged; any other is taken to be payable.
pub(crate) fn any_may_pay<L: Layout>(
    run: &mut Run<'_, '_, L>,
    players: Players,
    cost: Cost,
) -> bool {
    let [CostPart::Life(n)] = cost.parts() else {
        return true;
    };
    let table = run.game().table;
    let state = run.state();
    !cost.mana.is_zero()
        || run.in_turn_order(players).into_iter().any(|player| {
            !has_left(state, player) && life::can_pay_total(state, table, player, L::Life::from(*n))
        })
}

/// [`Effect::UnlessAny`]: "[Effect] unless any opponent pays [cost]". Each of `players` is
/// offered the cost in turn order, as "that player", until one pays
/// (see [CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)); a player who can't pay
/// is not asked. If none does, `effect` happens
/// ([CR 118.12a](https://yawgatog.com/resources/magic-rules/#R11812a)): "This means the same
/// thing as '[A player may do something else]. If [that player doesn't], [do something].'"
#[inline(never)]
fn unless_any<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    players: Players,
    cost: Cost,
) -> Flow {
    let paid = offer_any(run, effect, players, cost)?;
    run.carry_out_or_nothing((!paid).then_some(effect))?;
    run.paid_instead(paid);
    Ok(())
}

/// Offers each of `players` in turn order the cost that keeps `effect` from happening, as "that
/// player", until one pays, and returns whether one did.
fn offer_any<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    players: Players,
    cost: Cost,
) -> Result<bool, Stop> {
    let outer = run.as_that_player(None);
    let mut paid = false;
    for player in run.in_turn_order(players) {
        run.as_that_player(Some(player));
        paid = offer_unless(run, effect, Players::ThatPlayer, cost)?;
        if paid {
            break;
        }
    }
    run.as_that_player(outer);
    Ok(paid)
}

/// Whether a player pays to keep `ability`, a mana ability, from adding its mana
/// ([`vellum_card::Ability::mana_unless`]).
pub(crate) fn any_pays<L: Layout>(
    run: &mut Run<'_, '_, L>,
    ability: &'static vellum_card::Ability,
) -> Result<bool, Stop> {
    let crate::card::Behavior::Data(&Effect::UnlessAny {
        effect,
        players,
        cost,
    }) = ability.body()
    else {
        return Ok(false);
    };
    offer_any(run, effect, players, cost)
}

/// The objects an [`Effect::Unless`] question for mana or counters is about: the permanents that
/// a no would tap, destroy, sacrifice, exile or return to their owner's hand, as the Tabernacle at Pendrell
/// Vale's "destroy this creature unless you pay {1}" is about the creature that carries the
/// ability, or the spell that targeted a permanent which a no would counter, as ward's question
/// is. A counterspell's own question, "unless its controller pays {3}", stays about nothing. The player sees which permanent the payment keeps when several are asked in turn.
/// Any other effect leaves the question about nothing.
fn unless_about<L: Layout>(run: &Run<'_, '_, L>, effect: &'static Effect) -> Bitboard<L::Slot> {
    let (Effect::Destroy { objects, .. }
    | Effect::Sacrifice(objects)
    | Effect::Exile(objects)
    | Effect::Tap(objects)
    | Effect::Airbend(objects)
    | Effect::ReturnToHand(objects)
    | Effect::Counter(objects @ Objects::TriggeredOn)) = *effect
    else {
        return Bitboard::EMPTY;
    };
    run.scene().objects(objects)
}

/// The question of an [`Effect::Unless`] that asks for life, and the objects it is about. Where
/// the effect a no lets happen puts cards on the top or bottom of their owner's library, as
/// Sylvan Library's "For each of those cards, pay 4 life or put the card on top of your
/// library" does, the question is about those cards, and its no puts them at that end: the
/// player sees which card the payment keeps where it is. Otherwise it is about nothing.
fn unless_life_about<L: Layout>(
    run: &Run<'_, '_, L>,
    effect: &'static Effect,
) -> (Prompt, Bitboard<L::Slot>) {
    // "Put that card into your hand unless any opponent pays 3 life", and "put that card into
    // your graveyard unless you pay 2 life": which card.
    if let Effect::ReturnToHand(objects) | Effect::PutIntoGraveyard(objects) = *effect {
        return (UNLESS_LIFE, run.scene().objects(objects));
    }
    let Effect::PutIntoLibrary { objects, position } = *effect else {
        return (UNLESS_LIFE, Bitboard::EMPTY);
    };
    let end = match position {
        LibraryPosition::Top
        | LibraryPosition::TopAnyOrder
        | LibraryPosition::TopOwnerOrder
        | LibraryPosition::TopAnyOrderByController => Place::Top,
        LibraryPosition::Bottom
        | LibraryPosition::BottomRandom
        | LibraryPosition::BottomAnyOrder => Place::Bottom,
        LibraryPosition::TopOrBottom
        | LibraryPosition::FromTopOrBottom(_)
        | LibraryPosition::FromTop(_)
        | LibraryPosition::Below(_) => {
            return (UNLESS_LIFE, Bitboard::EMPTY);
        }
    };
    (
        UNLESS_LIFE.places(Place::None, end),
        run.scene().objects(objects),
    )
}

/// The discard of an [`Effect::Unless`]: the card `filter` accepts that `player` chooses to
/// discard so that `effect` does not happen, before it is discarded, or none. The cards `chosen`
/// already are to be discarded for something else.
///
/// Where the effect is itself a discard by that player, "discard two cards unless you
/// discard a basic land card", the question is the discard's own, asked as one card
/// instead of that many ([`Part::Instead`]); and with one card in hand both ways discard
/// it, so nothing is asked and the effect's discard takes it. Any other effect asks whether to
/// discard at all ([`Part::Whether`]), as "Ward—Discard a card." does.
fn choose_unless_discards<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    filter: crate::filter::Filter,
    chosen: Bitboard<L::Slot>,
) -> Result<Option<L::Slot>, Stop> {
    if crate::continuous::rule_change::cant_cause_discard(
        run.state(),
        run.scene().t,
        player,
        run.you(),
    ) {
        return Ok(None);
    }
    let instead_of = discards_of(run, effect, player)?;
    let (game, resolution) = run.resolving();
    let hand = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)))
        & !chosen;
    if instead_of.is_some_and(|cards| cards > 0) && hand.count() == 1 {
        return Ok(None);
    }
    let words = resolution.words(game);
    let cards = filter.select(game.state, game.table, hand, player, &words);
    let discard = Prompt::new(Purpose::Discard);
    let prompt = match instead_of {
        Some(count) => discard.most(u16::from(count)).part(Part::Instead),
        None => discard.most(1).part(Part::Whether),
    };
    resolution.described_by(filter, |resolution| {
        may_choose_discard(game, resolution, player, cards, prompt)
    })
}

/// The random discard of an [`Effect::Unless`]: whether `player` discarded `n` cards at random
/// so that the effect does not happen. A player with fewer cards can't pay and isn't asked
/// ([CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
#[cold]
#[inline(never)]
fn unless_discards_at_random<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    players: Players,
    n: u8,
) -> Result<bool, Stop> {
    if crate::continuous::rule_change::cant_cause_discard(
        run.state(),
        run.scene().t,
        player,
        run.you(),
    ) {
        return Ok(false);
    }
    let (game, resolution) = run.resolving();
    let hand = game
        .state
        .only_cards(game.state.zone(ZoneKey::Of(player, Zone::Hand)));
    let prompt = Prompt::new(Purpose::UnlessDiscardsAtRandom).count(u16::from(n));
    if hand.count() < u32::from(n)
        || !choices::yes_no(game, resolution, player, prompt, Bitboard::EMPTY)?
    {
        return Ok(false);
    }
    // Whichever cards chance picks from the hand pay the cost.
    discard::run_as_cost(run, hand, |run| {
        discard::at_random_instruction(run, players, Amount::Fixed(n))
    })?;
    Ok(true)
}
