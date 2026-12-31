//! Paying the mana cost of a mana ability activated at priority, as "{1}, {T}: Add {W}{U}." has.
//!
//! Implements: none. Pays the prices of the activations of CR 605.3, which `mana::pay` implements.

use vellum_kernel::stacks::TokenMultiplicity as _;

use crate::bitboard::Bitboard;
use crate::card::{Ability, ManaCost, ObjectAbility, Part, Prompt, Purpose};
use crate::casting::color_for_life::{self, special};
use crate::continuous::ability_cost::Begins;
use crate::continuous::rule_change;
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, index};
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, Pending, State};
use crate::table::GameTable;
use vellum_kernel::reference::Permanent;

use super::pool::Funds;
use super::priority::{activate_paid, price_payment, priced_ability, prices_as_paid};
use super::raised::kept_from_price;
use super::remembered::Paying;
use super::solver::Plans;

/// Whether `player` can pay `price`, the mana cost of the mana ability `a`, from `funds` with none
/// of `kept`, and the life its cost takes.
pub(super) fn pays<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    player: Seat,
    price: ManaCost,
    kept: Bitboard<L::Slot>,
    (slot, ability, a): (L::Slot, ObjectAbility, &Ability),
) -> bool {
    // The twins of a token pay for it, so it alone is kept from its price (see CR 605.3).
    if L::Multiplicity::SUPPORTED
        && s.multiplicity(slot) > 1
        && let Some((after, one)) = crate::zones::tokens::stack::one_apart(s, slot)
    {
        let kept = (kept & !Bitboard::single(slot)) | Bitboard::single(one);
        return Funds::of(&after, t, player)
            .is_ok_and(|funds| pays(&after, t, &funds, player, price, kept, (one, ability, a)));
    }
    let paying = price_payment(s, t, slot, a);
    let beside = paying.owes();
    let pays = |price: ManaCost, life: u16| {
        let paying = paying.owing(beside.saturating_add(life));
        Ok(prices_as_paid(s, t, player, slot, ability, price)
            .any(|price| funds.pays_without_outlets(s, t, price, kept, paying)))
    };
    if rule_change::payment_restricted(s, t, player) {
        return pays(price, 0).unwrap_or(false);
    }
    color_for_life::payable_so(s, t, player, price, beside.into(), pays).unwrap_or(false)
}

/// What the price of the mana ability `ability` of the permanent in `slot` is paid for, and what
/// may not be tapped or sacrificed for it.
pub(crate) fn price_terms<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
) -> (Paying<L>, Bitboard<L::Slot>) {
    let printed = priced_ability(s, t, slot, ability);
    let kept = kept_from_price(s, t, player, slot, ability, printed);
    (price_payment(s, t, slot, printed), kept)
}

/// Begins activating a mana-priced mana ability at priority: pays its mana price as a nested
/// payment (with its own permanent excluded), then pays its other costs and floats its mana.
#[cold]
#[inline(never)]
pub(super) fn begin_priced<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    begin_price(s, t, sink, permanent.slot(), ability, printed)
}

/// [`begin_priced`] for the object in `slot`, a permanent alone in its slot or a card in a graveyard
/// (`mana::graveyard`).
pub(super) fn begin_price<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    printed: &'static Ability,
) -> Result<(), Full> {
    let player = payer(s, t, slot);
    let x = super::announced::ask(s, t, sink, player, slot, (ability, printed))?;
    let price = crate::continuous::ability_cost::reduced_mana_at(
        s,
        t,
        player,
        slot,
        printed,
        x,
        Begins::Counted,
    );
    // Activating it is the acknowledgment that {0} takes (see CR 118.5).
    if price.is_zero() {
        return finish(s, t, sink, slot, ability, printed, x);
    }
    let paying = ColorForLife::Price {
        slot,
        ability,
        cost: price,
        x,
    };
    let Some(paid) = special::before(s, t, paying)? else {
        return Ok(());
    };
    pay_price(s, t, sink, slot, ability, paid.left_of(price), x)
}

/// Who pays the price of a mana ability of the object in `slot`: a permanent's controller, the player
/// who taps another player's land ([`super::borrowed`]), or for a card in a graveyard, which nobody controls and which nobody owns in a shared one, the player who
/// activates it at priority (see [CR 605.3a]): "A player may activate an activated mana ability
/// whenever they have priority".
///
/// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
pub(crate) fn payer<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Seat {
    if s.object(slot).on_battlefield() {
        super::borrowed::activator(s, t, slot)
    } else {
        s.turn().priority()
    }
}

/// Goes on with an activation at priority once its price is paid ([`activate_paid`]), or for a card
/// in a graveyard, `mana::graveyard`'s.
fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    printed: &'static Ability,
    x: u8,
) -> Result<(), Full> {
    let player = payer(s, t, slot);
    let marks = s.take_payment_marks(t, player);
    crate::stack::trigger::paid_from(s, t, sink, player, marks)?;
    if let Some(permanent) = s.permanent_at(slot) {
        return activate_paid(s, t, sink, permanent, ability, printed, x);
    }
    super::graveyard::finish(s, t, sink, player, slot, ability, printed)
}

/// Pays `price`, what is left of the mana cost of the mana ability `ability` of `slot` once
/// some of its symbols may have been paid with life, by the one payment plan there is, or asks how.
/// `x` is the X announced for it, which `price` counts already.
pub(crate) fn pay_price<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    price: ManaCost,
    x: u8,
) -> Result<(), Full> {
    let player = payer(s, t, slot);
    let printed = priced_ability(s, t, slot, ability);
    if price.is_zero() {
        return finish(s, t, sink, slot, ability, printed, x);
    }
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let exclude = kept_from_price(s, t, player, slot, ability, printed);
        let paying = price_payment(s, t, slot, printed);
        let (price, plans) = planned(s, t, sink, (slot, ability), price, exclude, greedy, paying)?;
        debug_assert!(
            !plans.is_empty(),
            "a mana-priced ability offered has a payable price"
        );
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            super::pay(s, t, sink, player, price, exclude, plan, paying)?;
            return finish(s, t, sink, slot, ability, printed, x);
        }
    }
    s.ask(Pending::ManaPrice {
        slot,
        ability,
        remaining: price,
        x,
    });
    Ok(())
}

/// The plans for `price`, what is left of the printed price of the mana ability `ability` of `slot`,
/// and the cost they pay, one of those it can be paid as ([`prices_as_paid`]).
#[allow(clippy::too_many_arguments)]
fn planned<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    (slot, ability): (L::Slot, ObjectAbility),
    price: ManaCost,
    exclude: Bitboard<L::Slot>,
    greedy: bool,
    paying: Paying<L>,
) -> Result<(ManaCost, Plans<L>), Full> {
    let player = payer(s, t, slot);
    let ways: Vec<_> = prices_as_paid(s, t, player, slot, ability, price).collect();
    let mut paid = price;
    let plans = super::plans_among(
        s,
        t,
        player,
        &mut paid,
        &ways,
        exclude,
        paying,
        &mut |way| super::plans(s, t, sink, player, way, exclude, greedy, paying),
    )?;
    Ok((paid, plans))
}

/// The question of paying `remaining` of a mana-priced mana ability activated at priority: a
/// payment plan, or under manual payment the next source or floating mana.
#[cold]
#[inline(never)]
pub(crate) fn mana_price_decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    remaining: ManaCost,
) -> Result<Decision<L>, Full> {
    let player = payer(s, t, slot);
    let printed = priced_ability(s, t, slot, ability);
    let paying = price_payment(s, t, slot, printed);
    let exclude = kept_from_price(s, t, player, slot, ability, printed);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let (kind, part) = if s.profile().payment == Payment::Manual {
        for way in prices_as_paid(s, t, player, slot, ability, remaining) {
            let options = super::manual_options(s, t, player, way, exclude, paying)?;
            for &option in super::ManualOption::<L>::into_opts(options).iter() {
                if !list.as_slice().contains(&option) {
                    list.push(option)?;
                }
            }
        }
        (DecisionKind::ManaPayment, Part::Pick)
    } else {
        let ability = (slot, ability);
        let (_, plans) = planned(s, t, sink, ability, remaining, exclude, false, paying)?;
        for i in 0..plans.len() {
            list.push(Opt::Plan(index::<L>(i)))?;
        }
        (DecisionKind::PaymentPlan, Part::Plan)
    };
    Ok(Decision {
        player,
        decider: player,
        kind,
        candidates: Candidates::Options(list),
        prompt: Prompt::new(Purpose::Mana).cost(remaining).part(part),
        about: Bitboard::single(slot),
        filter: None,
    })
}

/// Applies an answer to [`Pending::ManaPrice`], finishing the mana-priced activation once its
/// price is fully paid.
#[cold]
#[inline(never)]
pub(crate) fn pay_mana_price<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    ability: ObjectAbility,
    (remaining, x): (ManaCost, u8),
    option: Opt<L>,
) -> Result<(), Full> {
    let player = payer(s, t, slot);
    let printed = priced_ability(s, t, slot, ability);
    let exclude = kept_from_price(s, t, player, slot, ability, printed);
    let paying = price_payment(s, t, slot, printed);
    let remaining = if s.profile().payment == Payment::Manual {
        let option = super::ManualOption::from_opt(option).expect("a manual payment option");
        let spends = rule_change::spends_on_ability(s, t, player, slot, ability);
        let mut ways = spends.ways(spends.matched(remaining));
        let mut way = ways.next().expect("a price is paid as some cost");
        // The first cost that offers the option, where there are several.
        for other in ways {
            let options = super::manual_options(s, t, player, way, exclude, paying)?;
            if options.as_slice().contains(&option) {
                break;
            }
            way = other;
        }
        let left =
            super::manual::manual_pay_price(s, t, sink, player, way, option, exclude, paying)?;
        spends.unpaid(remaining, way, left)
    } else {
        let Opt::Plan(i) = option else {
            unreachable!("a payment plan for a mana-priced ability");
        };
        let ability = (slot, ability);
        let (price, plans) = planned(s, t, sink, ability, remaining, exclude, false, paying)?;
        let plan = plans.get(i.into()).expect("an offered plan");
        super::pay(s, t, sink, player, price, exclude, plan, paying)?;
        ManaCost::NONE
    };
    if remaining.is_zero() {
        s.settle_question();
        finish(s, t, sink, slot, ability, printed, x)
    } else {
        s.ask(Pending::ManaPrice {
            slot,
            ability,
            remaining,
            x,
        });
        Ok(())
    }
}
