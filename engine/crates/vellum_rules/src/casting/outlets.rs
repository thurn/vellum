//! Outlets activated in the middle of a payment: mana abilities whose cost takes objects their
//! controller chooses, as "Sacrifice an artifact: Add {C}{C}" and "Discard a card: Add {B}" do (see
//! [CR 605.3a]): "A player may activate an activated mana ability whenever they have priority,
//! whenever they are casting a spell or activating an ability that requires a mana payment, or
//! whenever a rule or effect asks for a mana payment".
//!
//! The solver does not plan outlets, so a payment by plan in which the payer controls one
//! offers the plans that pay the whole cost, then each mana ability that may have to add its
//! mana to the pool first ([`mana::floats_first`]), then each outlet (a tapped permanent can
//! still be sacrificed). A payment by hand offers the outlets beside its taps. Every
//! option is offered only if the rest of the cost is still payable after it, so every sequence
//! of answers ends with the cost paid. Choosing an outlet asks which permanent it takes, one
//! for each set of interchangeable permanents, and then which color it adds where it adds any
//! color; a question with one answer is not asked. An outlet that adds mana in any
//! combination of colors asks for each color. An outlet whose mana goes to a chosen player asks who
//! that is and is never activated unasked ([`payees`]). An outlet with a mana cost of its own is activated at
//! priority alone.
//!
//! Implements: none. Offers and carries out outlet activations during a payment (CR 605.3a).
//!
//! [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a

use crate::bitboard::Bitboard;
use crate::card::{ChosenKind, ManaColor, ManaCost, ObjectAbility, Part, Prompt, Purpose};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::interpret::catalog;
use crate::layout::{Layout, Queue, index};
use crate::mana::{self, Made, Outlet, Paying};
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{CastStep, Casting, FirstColors, OutletPaid, OutletPayment, Pending, State};
use crate::table::{Capability, GameTable, is_outlet_mana};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::layout::PaymentCost;

use super::activation_payment::{self, ActivationPayment};
use super::costs::{spent_by_entry, total_cost};
use super::mana_payment::{self, PermanentCost};
use super::steps::{after_mana, ask_plan, pay_mana as pay_again, top};
use super::{owed, spent};

mod evidence;
mod from_lands;
mod options;
pub(super) use from_lands::Before;
pub(crate) use from_lands::payable_by_steps;
pub(super) use options::payable_through;
use options::{Found, step_options};
mod paid_life;
mod payees;
mod picks;
mod resolving;
pub(super) use paid_life::beside_plans;
pub(crate) use payees::{asks_to_give, gives_mana};
pub(super) use picks::{begin_outlet, takes_any};
use picks::{perform_pick, takes};
pub(super) use resolving::pay_resolving;

/// Whether the rest of a cost, `ManaCost`, is still payable in a state a step of the payment
/// leaves.
type Keeps<'a, L> = &'a dyn Fn(&State<L>, PaymentCost<L>) -> Result<bool, Full>;

/// Whether a payment by `player` offers outlets: when they control an outlet that
/// could take a permanent now.
#[inline]
pub(super) fn offered<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    t.can(Capability::ManaOutlet) && controls_outlet(s, t, player)
}

#[cold]
#[inline(never)]
fn controls_outlet<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    !mana::outlets(s, t, player, Bitboard::EMPTY).is_empty()
}

/// Whether ability `ability` of the permanent in `slot` is an outlet.
pub(super) fn is_outlet<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    t.can(Capability::PricedMana)
        && s.abilities(t, slot)
            .any(|(a, printed)| a == ability && is_outlet_mana(printed))
}

/// Whether the rest of the cost of the spell or ability being cast is payable in `after`: with
/// its other costs too, for a spell that sacrifices a permanent as it is cast, and the
/// alternative of its choice of costs that the casting `c` chose.
#[allow(clippy::type_complexity, reason = "a closure's type can't be named")]
fn casting_keeps<'t, L: Layout>(
    s: &State<L>,
    t: &'t GameTable,
    c: &Casting<L>,
) -> Result<impl Fn(&State<L>, PaymentCost<L>) -> Result<bool, Full> + use<'t, L>, Full> {
    let c = *c;
    let before = Before::of(s, t, c.player, owed::paying(s, t, &c))?;
    Ok(move |after: &State<L>, mut cost| {
        let spent_at_once;
        let mut after = after;
        if let Some(before) = &before {
            let mut rest = None;
            spent_at_once = simulate(after, t, |after, sink| {
                rest = before.spend_made(after, t, sink, cost)?;
                Ok(())
            })?;
            let Some((rest, _)) = rest else {
                return Ok(false);
            };
            (after, cost) = (&spent_at_once, rest);
        }
        let entry = top(after);
        let paying = owed::paying(after, t, &c);
        if c.assisting().is_some() {
            return mana::payable(after, t, c.player, cost, Bitboard::EMPTY, paying);
        }
        let spent = spent_by_entry(after, t, entry);
        if let Some(other) = PermanentCost::of_entry(after, t, entry, c.cost_choice()) {
            return other
                .with_squad(c.replicates.to_u64())
                .payable(after, t, cost, spent, paying);
        }
        if let Some(payment) = ActivationPayment::of_entry(after, t, entry, cost, &c) {
            return payment.payable(after, t, cost);
        }
        mana::payable(after, t, entry.controller(), cost, spent, paying)
    })
}

/// Whether the plans and outlets that a payment of the spell or ability `c` casts offers can pay
/// `cost`, which is what mana has left to pay, with its other parts payable after.
pub(super) fn rest_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<bool, Full> {
    casting_keeps(s, t, c)?(s, cost)
}

/// The most outlet activations a payment of `cost` needs before its plan: each adds at least
/// one mana, and a payment that spends none of one activation's mana is still a payment
/// without it, since the activation only takes permanents away. So a search for a payment
/// through outlets ([`payable_through`] under a `keeps` that searches again) is cut off at
/// this depth. Without the cut, an activation whose color the cost does not need, as white
/// for a {G} that only an outlet can make, kept the rest payable while any permanent was left
/// to take, so the search took every permanent, one level of recursion each, before it tried
/// another color: past a search thread's stack in a game with many creature tokens.
pub(super) fn most_activations<L: Layout>(cost: PaymentCost<L>) -> u64 {
    cost.payment_symbols() + mana::most_generic(cost)
}

/// What no step of the payment for the entry on top of the stack may tap or sacrifice: the
/// source its cost taps or sacrifices ([`spent_by_entry`]), which the cost pays with itself.
///
/// Nor may an outlet take the cards that [`Paying::spared`] names.
fn paid_with_itself<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let entry = top(s);
    let spent = spent_by_entry(s, t, entry);
    if t.can(Capability::CardOutlet) {
        // Which cards are spared does not depend on what the spell costs.
        spent | Paying::entry(s, t, entry, false).spared_cards()
    } else {
        spent
    }
}

/// `outlets` with the ways to pay each ability's cost together.
pub(super) fn by_ability<L: Layout>(outlets: &[Outlet<L>]) -> impl Iterator<Item = &[Outlet<L>]> {
    outlets.chunk_by(|a, b| (a.slot, a.ability) == (b.slot, b.ability))
}

/// The option of activating the outlet with these `ways` to pay its cost.
pub(super) fn activation<L: Layout>(ways: &[Outlet<L>]) -> Opt<L> {
    Opt::Activate {
        slot: ways[0].slot,
        ability: ways[0].ability,
    }
}

/// The permanents the outlets in `outlets` could sacrifice or exile, those that sacrifice themselves
/// among them.
pub(super) fn sacrificed<L: Layout>(outlets: &[Outlet<L>]) -> Bitboard<L::Slot> {
    (outlets.iter()).fold(Bitboard::EMPTY, |all, o| all | o.sacrificed())
}

/// `s` after `act`, with the layers brought up to date and nothing recorded.
pub(super) fn simulate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    act: impl FnOnce(&mut State<L>, &mut Sink<L>) -> Result<(), Full>,
) -> Result<State<L>, Full> {
    let mut after = s.clone();
    crate::coverage::without_recording(|| {
        let mut sink = Sink::off();
        act(&mut after, &mut sink)?;
        crate::continuous::layers::refresh(&mut after, t, &mut sink)
    })?;
    Ok(after)
}

/// The kinds of mana outlet `o` may add, as one bit each.
fn kinds<L: Layout>(o: &Outlet<L>) -> impl Iterator<Item = ManaColor> {
    let kinds = o.kinds();
    (0..6)
        .filter(move |&k| kinds & (1 << k) != 0)
        .map(|k| ManaColor::ALL[k])
}

/// The colors, a bit per [`ManaColor`], that outlet `o` taking the objects in `paid` may add
/// after `first`, with `cost` still payable after.
fn colors<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    first: FirstColors,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<u8, Full> {
    let mut out = 0;
    for color in kinds(o) {
        for made in Made::completions(o.printed, first, color) {
            if outcome_keeping(s, t, o, paid, made, cost, keeps)?.is_some() {
                out |= 1 << color.index();
                break;
            }
        }
    }
    Ok(out)
}

/// An outlet product that leaves the spell's cost payable. With no competing replacements,
/// the ordinary activation resolves its fixed result.
struct PayableOutlet(Option<mana::ManaProduct>);

/// A replacement outcome for this activation that still lets the spell be paid.
fn outcome_keeping<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    made: Made,
    cost: PaymentCost<L>,
    keeps: Keeps<'_, L>,
) -> Result<Option<PayableOutlet>, Full> {
    for product in mana::outlet_products(s, t, o.slot, o.printed, paid)? {
        let after = simulate(s, t, |after, sink| {
            mana::activate_outlet(after, t, sink, o.slot, o.ability, paid, made, product)
        })?;
        if keeps(&after, cost)? {
            return Ok(Some(PayableOutlet(product)));
        }
    }
    Ok(None)
}

/// The ways to pay the cost of the outlet that ability `ability` of the permanent in `slot` is,
/// taking none of `exclude`: once an object is in `paid`, the one way that takes objects of its
/// zone ([`crate::table::OutletCost::Forage`]). `paying` is what the mana pays for: what its
/// cost still has to move is no object of an outlet's either.
#[allow(clippy::too_many_arguments)]
fn ways<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: Bitboard<L::Slot>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Vec<Outlet<L>> {
    let zone = paid.min(|slot| slot).map(|one| s.object(one).zone());
    let mut ways = mana::outlets_for(s, t, player, exclude, paying);
    ways.retain(|o| {
        (o.slot, o.ability) == (slot, ability) && zone.is_none_or(|zone| zone == o.chosen.zone)
    });
    assert!(!ways.is_empty(), "an outlet offered can be paid");
    ways
}

/// The way that the objects in `paid` pay, all of them chosen; `None` while one is still to
/// choose. `ended` says whether the player has ended the choice of cards that collect evidence.
fn paid_whole<L: Layout>(
    ways: &[Outlet<L>],
    paid: Bitboard<L::Slot>,
    ended: bool,
) -> Option<&Outlet<L>> {
    match ways {
        [o] if o.evidence().is_some() => ended.then_some(o),
        [o] if paid.one_per_stack().count() == o.takes => Some(o),
        _ => None,
    }
}

/// The color of mana a color answer names.
fn color_of<L: Layout>(option: Option<Opt<L>>) -> ManaColor {
    let ChosenValue::Color(colors) = catalog::value(ChosenKind::Color, option) else {
        unreachable!("a color among a color's candidates");
    };
    ManaColor::ALL[colors.0.trailing_zeros() as usize]
}

/// Pays the mana of a spell or ability being cast by plan, where its payer controls an outlet
/// ([`super::steps::pay_mana`]): the first plan under [`Payment::Greedy`] if there is one, else
/// the option [`mana_payment::taken_alone`] takes, else the question of [`CastStep::Plan`].
pub(super) fn pay_mana<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    cost: PaymentCost<L>,
    payment: Payment,
) -> Result<(), Full> {
    let greedy = payment == Payment::Greedy;
    let mut matched = cost;
    let plans = mana_payment::plans(s, t, sink, &c, &mut matched, greedy)?;
    if greedy && let Some(plan) = plans.get(0) {
        let paying = owed::paying(s, t, &c);
        let exclude = paid_with_itself(s, t);
        let spent = mana::pay(s, t, sink, c.player, matched, exclude, plan, paying)?;
        spent::record(s, t, sink, &c, spent)?;
        return after_mana(s, t, sink, c);
    }
    let options = plan_options(s, t, sink, &c, cost)?;
    if options.is_empty() && activation_payment::float_for_untaps(s, t, sink, &c, cost)? {
        return pay_again(s, t, sink, c);
    }
    // An offered spell is payable: a question with no option could not be answered.
    assert!(!options.is_empty(), "a spell offered is payable");
    let alone = greedy
        || all_alike(s, options.as_slice()) && !crate::turn::stops::asks_payment(s, c.player);
    if let Some(option) = mana_payment::taken_alone(s, t, &options, alone) {
        return take(s, t, sink, c, option, greedy);
    }
    ask_plan(s, c);
    Ok(())
}

/// Whether `options` offers only one choice, or activations of the same ability on alike
/// permanents, so that holding them in separate slots asks no question a shared stack skips.
fn all_alike<L: Layout>(s: &State<L>, options: &[Opt<L>]) -> bool {
    let Some(&first) = options.first() else {
        return false;
    };
    if options.len() == 1 {
        return true;
    }
    let Opt::Activate {
        slot: first_slot,
        ability: first_ability,
    } = first
    else {
        return false;
    };
    let sig = s.signature(first_slot);
    options[1..].iter().all(|&opt| {
        matches!(
            opt,
            Opt::Activate { slot, ability }
                if ability == first_ability && s.signature(slot) == sig
        )
    })
}

/// The options of [`CastStep::Plan`] where the payer controls an outlet: the plans, then what
/// [`step_options`] adds, then the life they may pay for mana ([`paid_life`]).
fn plan_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    cost: PaymentCost<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut matched = cost;
    let plans = mana_payment::plans(s, t, sink, c, &mut matched, false)?;
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for i in 0..plans.len() {
        out.push(Opt::Plan(index::<L>(i)))?;
    }
    let paying = owed::paying(s, t, c);
    let exclude = paid_with_itself(s, t);
    step_options(
        s,
        t,
        c.player,
        cost,
        exclude,
        paying,
        &casting_keeps(s, t, c)?,
        Found::All(&mut out),
    )?;
    paid_life::options(s, t, c.player, cost, &casting_keeps(s, t, c)?, &mut out)?;
    Ok(out)
}

/// The question of [`CastStep::Plan`] where the payer controls an outlet.
pub(super) fn plan_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let cost = total_cost(s, t, top(s), c)?;
    let list = plan_options(s, t, sink, c, cost)?;
    let prompt = Prompt::new(Purpose::Mana)
        .cost(cost.prompt_cost())
        .part(Part::Plan);
    Ok(Decision::options(
        c.player,
        DecisionKind::PaymentPlan,
        list,
        prompt,
    ))
}

/// Carries out the answer `option` to [`CastStep::Plan`] where the payer controls an outlet.
pub(super) fn take<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Opt<L>,
    greedy: bool,
) -> Result<(), Full> {
    let entry = top(s);
    let cost = total_cost(s, t, entry, &c)?;
    let paying = owed::paying(s, t, &c);
    if let Opt::Plan(i) = option {
        let mut matched = cost;
        let plans = mana_payment::plans(s, t, sink, &c, &mut matched, false)?;
        let plan = plans.get(i.into()).expect("an offered plan");
        let exclude = paid_with_itself(s, t);
        let spent = mana::pay(s, t, sink, c.player, matched, exclude, plan, paying)?;
        spent::record(s, t, sink, &c, spent)?;
        return after_mana(s, t, sink, c);
    }
    if let Opt::Activate { slot, ability } = option
        && is_outlet(s, t, slot, ability)
    {
        let payment = OutletPayment::Plan(cost);
        return begin_outlet(s, t, sink, c, slot, ability, payment, greedy);
    }
    // A mana ability of a permanent an outlet could sacrifice: its mana floats.
    let option = mana::ManualOption::from_opt(option).expect("a manual payment option");
    let before = Before::of(s, t, c.player, paying)?;
    mana::manual_pay(s, t, sink, c.player, ManaCost::NONE, option, paying)?;
    let cost = spend_step(s, t, sink, &c, before, cost)?;
    if ActivationPayment::of_entry(s, t, top(s), cost, &c).is_some() {
        crate::continuous::layers::refresh(s, t, sink)?;
    }
    c.step = CastStep::PlanAfterMana { cost };
    pay_again(s, t, sink, c)
}

/// Asks which color the outlet adds, taking the objects in `paid` and after `first`, unless one
/// color keeps the rest payable or `greedy` takes the first; then activates it.
#[allow(clippy::too_many_arguments)]
fn choose_color<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: Bitboard<L::Slot>,
    mut first: FirstColors,
    payment: OutletPayment<L>,
    greedy: bool,
) -> Result<(), Full> {
    let paying = Paying::of_cast(s, t, top(s), &c);
    let exclude = paid_with_itself(s, t);
    let ways = ways(s, t, c.player, slot, ability, paid, exclude, paying);
    let o = paid_whole(&ways, paid, true).expect("every object chosen");
    if o.printed.is_for_chosen_player() {
        let cost = payment.remaining();
        let made = payees::choose(
            s,
            t,
            sink,
            c.player,
            o,
            paid,
            cost,
            &casting_keeps(s, t, &c)?,
        )?;
        return activate(s, t, sink, c, o, paid, made, payment);
    }
    loop {
        let cost = payment.remaining();
        let colors = colors(s, t, o, paid, first, cost, &casting_keeps(s, t, &c)?)?;
        debug_assert!(colors != 0, "an object offered keeps the cost payable");
        if !greedy && !colors.is_power_of_two() {
            c.step = CastStep::Outlet {
                slot,
                ability,
                paid: OutletPaid::of(paid)
                    .after(first)
                    .ending(o.evidence().is_some()),
                payment,
            };
            s.ask(Pending::Casting(c));
            return Ok(());
        }
        let color = ManaColor::ALL[colors.trailing_zeros() as usize];
        if let Some(made) = Made::chosen(o.printed, first, color) {
            return activate(s, t, sink, c, o, paid, made, payment);
        }
        first = first.with(color);
    }
}

/// What is left of `cost` after a step of the payment for `c`, which began as `before` was.
pub(super) fn spend_step<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: &Casting<L>,
    before: Option<Before<L>>,
    cost: PaymentCost<L>,
) -> Result<PaymentCost<L>, Full> {
    let Some(before) = before else {
        return Ok(cost);
    };
    let (left, spent) = before
        .spend_made(s, t, sink, cost)?
        .expect("an offered step spends what it makes");
    spent::record(s, t, sink, c, spent)?;
    Ok(left)
}

/// Activates the outlet and goes back to the payment: to its plans, or to the manual profile's
/// next tap.
#[allow(clippy::too_many_arguments)]
fn activate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    o: &Outlet<L>,
    paid: Bitboard<L::Slot>,
    made: Made,
    payment: OutletPayment<L>,
) -> Result<(), Full> {
    let before = Before::of(s, t, c.player, owed::paying(s, t, &c))?;
    let OutletPayment::Plan(cost) = payment else {
        mana::activate_outlet(s, t, sink, o.slot, o.ability, paid, made, None)?;
        let remaining = spend_step(s, t, sink, &c, before, payment.remaining())?;
        if remaining.is_zero() && remaining != payment.remaining() {
            return after_mana(s, t, sink, c);
        }
        c.step = CastStep::Manual { remaining };
        s.ask(Pending::Casting(c));
        return Ok(());
    };
    let product = outcome_keeping(s, t, o, paid, made, cost, &casting_keeps(s, t, &c)?)?
        .expect("an offered outlet has an outcome that pays the cost");
    mana::activate_outlet(s, t, sink, o.slot, o.ability, paid, made, product.0)?;
    let cost = spend_step(s, t, sink, &c, before, cost)?;
    c.step = CastStep::PlanAfterMana { cost };
    if activation_payment::needs_planner(t) {
        crate::continuous::layers::refresh(s, t, sink)?;
    }
    pay_again(s, t, sink, c)
}

/// The question of [`CastStep::Outlet`]: which object the outlet takes next, then, with every
/// object its cost takes in `paid`, which color it adds.
pub(super) fn outlet_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: OutletPaid<L>,
    payment: OutletPayment<L>,
) -> Result<Decision<L>, Full> {
    let cost = payment.remaining();
    let (paid, first, ended) = (paid.slots(), paid.first, paid.ended);
    let paying = Paying::of_cast(s, t, top(s), c);
    let exclude = paid_with_itself(s, t);
    let ways = ways(s, t, c.player, slot, ability, paid, exclude, paying);
    let keeps = casting_keeps(s, t, c)?;
    let Some(o) = paid_whole(&ways, paid, ended) else {
        if let Some((o, n)) = evidence::collecting(&ways) {
            let options = evidence::options(s, t, c.player, o, n, paid, cost, &keeps)?;
            return Ok(mana::outlet_evidence(c.player, n, options));
        }
        let able = takes(s, t, &ways, paid, cost, &keeps)?;
        return Ok(pick_decision(&ways, c.player, able, paid));
    };
    let colors = colors(s, t, o, paid, first, cost, &keeps)?;
    color_decision(t, c.player, colors, Bitboard::single(slot))
}

/// The question which object the outlet with these `ways` to pay its cost takes next, among
/// `able`, with those in `paid` chosen.
fn pick_decision<L: Layout>(
    ways: &[Outlet<L>],
    player: Seat,
    able: Bitboard<L::Slot>,
    paid: Bitboard<L::Slot>,
) -> Decision<L> {
    let parts: Vec<_> = ways.iter().map(|o| (o.action, o.chosen)).collect();
    let most = ways.iter().map(|o| o.takes).max().unwrap_or(0);
    let left = u16::try_from(most - paid.one_per_stack().count()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(mana::pick_purpose(&parts)).most(left);
    Decision {
        player,
        decider: player,
        kind: DecisionKind::ChooseObject,
        candidates: Candidates::Objects(able),
        prompt,
        about: Bitboard::EMPTY,
        filter: None,
    }
}

/// The question which of `colors`, a bit per [`ManaColor`], an outlet adds.
fn color_decision<L: Layout>(
    t: &GameTable,
    player: Seat,
    colors: u8,
    about: Bitboard<L::Slot>,
) -> Result<Decision<L>, Full> {
    let prompt = Prompt::new(Purpose::ManaColor);
    catalog::decision_among(t, player, ChosenKind::Color, prompt, about, |n| {
        matches!(ChosenValue::<L>::of_number(ChosenKind::Color, n),
            Some(ChosenValue::Color(c)) if c.0 & colors != 0)
    })
}

/// Applies the answer to [`CastStep::Outlet`].
#[allow(clippy::too_many_arguments)]
pub(super) fn perform_outlet<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    paid: OutletPaid<L>,
    payment: OutletPayment<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let (paid, first, ended) = (paid.slots(), paid.first, paid.ended);
    let paying = Paying::of_cast(s, t, top(s), &c);
    let exclude = paid_with_itself(s, t);
    let ways = ways(s, t, c.player, slot, ability, paid, exclude, paying);
    let Some(o) = paid_whole(&ways, paid, ended) else {
        if evidence::collecting(&ways).is_some() && option == Some(Opt::Done) {
            return choose_color(
                s,
                t,
                sink,
                c,
                slot,
                ability,
                paid,
                FirstColors::NONE,
                payment,
                false,
            );
        }
        let next = object
            .or(option.and_then(|o| o.object_named(s)))
            .expect("an object for the outlet");
        return perform_pick(s, t, sink, c, slot, ability, paid, next, payment);
    };
    let color = color_of(option);
    let Some(made) = Made::chosen(o.printed, first, color) else {
        let first = first.with(color);
        return choose_color(s, t, sink, c, slot, ability, paid, first, payment, false);
    };
    activate(s, t, sink, c, o, paid, made, payment)
}

/// The options of [`CastStep::Manual`] where the payer controls an outlet: each tap and each
/// floating mana that [`mana::manual_candidates`] lists, then each outlet, each only if the
/// rest of `remaining` is still payable after it, counting what outlets add.
pub(super) fn manual_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    remaining: PaymentCost<L>,
    paying: Paying<L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let exclude = paid_with_itself(s, t);
    let keeps = casting_keeps(s, t, c)?;
    manual_options_keeping(s, t, c.player, remaining, exclude, paying, &keeps)
}

/// [`manual_options`] with `keeps` judging what follows, none of the options tapping or
/// sacrificing `exclude`.
fn manual_options_keeping<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    remaining: PaymentCost<L>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
    keeps: Keeps<'_, L>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let outlets = mana::outlets_for(s, t, player, exclude, paying);
    let fodder = sacrificed(&outlets);
    for &option in mana::manual_candidates(s, t, player, remaining, paying, fodder)?.iter() {
        if option.slot().is_some_and(|slot| exclude.contains(slot)) {
            continue;
        }
        let mut rest = remaining;
        let after = simulate(s, t, |after, sink| {
            rest = mana::manual_pay(after, t, sink, player, remaining, option, paying)?.0;
            Ok(())
        })?;
        if keeps(&after, rest)? {
            out.push(option.into())?;
        }
    }
    for ways in by_ability(&outlets) {
        if takes_any(s, t, ways, remaining, keeps)? {
            out.push(activation(ways))?;
        }
    }
    Ok(out)
}
