//! Plotting the top card of a library, which an effect lets a player do
//! ([`Governed::PlotFromLibraryTop`](vellum_card::Governed::PlotFromLibraryTop)): the plot ability
//! the effect gives the card, whose cost is the card's mana cost.
//!
//! The player pays that cost, exiles the card and it becomes plotted. The card's own plot ability,
//! if it has one, is offered and taken as it is from a hand
//! (`crate::casting::legal::activation`), once [`allows`] says it works in the library.
//!
//! Implements: CR 702.170f

use vellum_card::{ManaCost, Prompt, Purpose, Words};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::actions::exile;
use crate::bitboard::Bitboard;
use crate::casting::color_for_life::{self, special};
use crate::casting::permit;
use crate::continuous::rule_change;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Paying};
use crate::objects::face_down;
use crate::profile::Payment;
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, Pending, RuleKind, State, Zone};
use crate::table::GameTable;

/// The top card of `player`'s library, if an effect lets them plot it from there: a nonland card
/// ([CR 702.170f]): "An effect may allow the plot ability of a card to function in a zone other
/// than a player’s hand." None, and no search, in a game whose cards say nothing of the kind.
///
/// [CR 702.170f]: https://yawgatog.com/resources/magic-rules/#R702170f
#[inline]
pub(crate) fn source<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<L::Slot> {
    if t.rules_of(RuleKind::PlotFromLibraryTop).is_empty() {
        return None;
    }
    top(s, t, player)
}

#[cold]
#[inline(never)]
fn top<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<L::Slot> {
    if rule_change::permissions(s, t, player, RuleKind::PlotFromLibraryTop).is_empty() {
        return None;
    }
    let slot = s.library_cards_from_top(player).next()?;
    (vellum_card::effect::build::nonland().matches(s, t, slot, player, &Words::NONE))
        .then_some(slot)
}

/// Whether the plot ability `ability` of the card in `slot` works there, on top of `player`'s
/// library, by such an effect.
#[cold]
#[inline(never)]
pub(crate) fn allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: &vellum_card::Ability,
) -> bool {
    s.object(slot).zone() == Zone::Library
        && ability.is_plot()
        && source(s, t, player) == Some(slot)
}

/// What the plot ability the effect gives the card in `slot` costs: its mana cost, with 0 for X.
/// None for a card with no mana cost (see [CR 118.6]): "Attempting to cast a spell or activate an
/// ability that has an unpayable cost is a legal action. However, attempting to pay an unpayable
/// cost is an illegal action."
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[allow(
    clippy::disallowed_methods,
    reason = "a card in a library has its front face's characteristics"
)]
fn cost<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<ManaCost> {
    let front = s.card_def(t, slot)?.front();
    (front.has_mana_cost).then(|| s.copiable(slot).mana_cost(t).with_x(0))
}

/// The payment of the plot cost `cost`, which mana restricted to costs that contain {C} may pay if
/// it has that symbol.
fn paying_for<L: Layout>(cost: &ManaCost) -> Paying<L> {
    Paying::NOTHING.with_colorless(mana::has_colorless_symbol(cost))
}

/// The payment of `remaining`, what is left of the cost to plot the card in `slot` once some mana
/// was paid: the whole cost says whether it contains {C}, though that symbol may be paid already.
fn paying_rest<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    remaining: &ManaCost,
) -> Paying<L> {
    paying_for(&cost(s, t, slot).unwrap_or(*remaining))
}

/// Appends the special action to `player`'s priority options where they may take it and pay for
/// it. Plot is taken with the timing of a sorcery (see CR 116.2k).
#[inline]
pub(crate) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if let Some(slot) = source(s, t, player) {
        option(s, t, player, slot, out)?;
    }
    Ok(())
}

#[cold]
#[inline(never)]
fn option<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if crate::casting::sorcery_timing(s, player)
        && let Some(cost) = cost(s, t, slot)
        && color_for_life::payable_so(s, t, player, cost, 0, |cost, life| {
            payable(s, t, player, cost, life)
        })?
    {
        out.push(Opt::PlotTop(slot))?;
    }
    Ok(())
}

/// Whether `player` can pay `cost`, some of its Phyrexian symbols with life, beside the `owed` life
/// that they pay for its other symbols.
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    owed: u16,
) -> Result<bool, Full> {
    Ok(!lives(s, t, player, cost, owed)?.is_empty())
}

/// The least life `player` must pay for symbols of a color to plot the card in `slot`.
pub(crate) fn least_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Result<u8, Full> {
    let Some(cost) = cost(s, t, slot) else {
        return Ok(0);
    };
    let paying = ColorForLife::Plotting { player, slot, cost };
    let for_color = special::least_life(s, t, player, paying)?;
    if for_color > 0 {
        return Ok(for_color);
    }
    Ok(match lives(s, t, player, cost, 0)?.as_slice().first() {
        Some(&Opt::Number(n)) => n.to_u8_saturating().saturating_mul(2),
        _ => 0,
    })
}

/// How many of the Phyrexian symbols of `cost` the player may pay with 2 life each, beside the
/// `owed` life they pay for its other symbols, and then pay the rest with mana (see [CR 107.4f]): "A Phyrexian mana symbol represents a cost that can be
/// paid either with one mana of its color or by paying 2 life." Only 0 for a cost with none.
///
/// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
fn lives<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    owed: u16,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in 0..=mana::life_symbols_of_action(s, t, player, cost.phyrexian()) {
        let total = owed.saturating_add(2 * u16::from(n));
        let has_life = L::Life::try_from_u64(total.into())
            .is_some_and(|total| life::can_pay_total(s, t, player, total));
        let paying = paying_for(&cost).owing(total);
        if has_life
            && mana::payable(
                s,
                t,
                player,
                rule_change::as_paid(s, t, player, cost.paying_life(n))?,
                Bitboard::EMPTY,
                paying,
            )?
        {
            out.push(Opt::Number(L::Count::from(n)))?;
        }
    }
    Ok(out)
}

/// Takes the special action: pays the mana cost of the card in `slot` by the one payment there
/// is, or asks how, then plots it.
///
/// See [CR 116.3](https://yawgatog.com/resources/magic-rules/#R1163): "If a player takes a special
/// action, that player receives priority afterward."
pub(crate) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    s.give_priority(player);
    let cost = cost(s, t, slot).expect("a card offered to plot has a mana cost");
    let paying = ColorForLife::Plotting { player, slot, cost };
    let Some(paid) = special::before(s, t, paying)? else {
        return Ok(());
    };
    pay_rest(s, t, sink, player, slot, paid.left_of(cost))
}

/// Pays `cost`, what is left of the mana cost once some of its symbols may have been paid with
/// life, and plots the card.
pub(crate) fn pay_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    cost: ManaCost,
) -> Result<(), Full> {
    if let &[Opt::Number(n)] = lives(s, t, player, cost, 0)?.as_slice() {
        let n = n.to_u8_saturating();
        return pay_with_life(s, t, sink, player, slot, cost, n);
    }
    s.ask(Pending::PlottingTop {
        player,
        slot,
        remaining: cost,
    });
    Ok(())
}

/// Pays `life` of the Phyrexian symbols of `cost` with life, then goes on to its mana.
fn pay_with_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    cost: ManaCost,
    life: u8,
) -> Result<(), Full> {
    if life > 0 {
        let amount = L::Life::from(2 * life);
        life::lose_alone(&mut Game::new(s, t, sink), player, amount)?;
        life::paid(&mut Game::new(s, t, sink), player, amount)?;
    }
    let paying = paying_for(&cost);
    let mut remaining = cost.paying_life(life);
    if remaining.is_zero() {
        return finish(s, t, sink, player, slot);
    }
    if s.profile().payment != Payment::Manual {
        let greedy = s.profile().payment == Payment::Greedy;
        let asked = remaining;
        let plans = face_down::plans(s, t, sink, player, &mut remaining, greedy, paying)?;
        debug_assert!(!plans.is_empty(), "the action is offered only when payable");
        if let Some(plan) = plans.only()
            && !crate::turn::stops::asks_payment(s, player)
        {
            face_down::pay_plan(s, t, sink, player, remaining, plan, paying)?;
            return finish(s, t, sink, player, slot);
        }
        remaining = asked;
    }
    s.ask(Pending::PlottingTop {
        player,
        slot,
        remaining,
    });
    Ok(())
}

/// The question of how many of the cost's Phyrexian symbols are paid with life, while it has
/// some, and then of paying the mana that `remaining` holds.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<Decision<L>, Full> {
    let Pending::PlottingTop {
        player,
        slot,
        remaining,
    } = *s.pending()
    else {
        unreachable!("asked only while a card is being plotted");
    };
    if remaining.phyrexian() == 0 {
        let paying = paying_rest(s, t, slot, &remaining);
        return face_down::special_action_payment(s, t, sink, player, remaining, paying);
    }
    let prompt = Prompt::new(Purpose::PhyrexianCost)
        .cost(remaining)
        .most(u16::from(remaining.phyrexian()));
    let options = lives(s, t, player, remaining, 0)?;
    Ok(Decision::options(
        player,
        DecisionKind::Mode,
        options,
        prompt,
    ))
}

/// Applies an answer to [`decision`], and plots the card once its cost is paid.
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    remaining: ManaCost,
    option: Opt<L>,
) -> Result<(), Full> {
    if remaining.phyrexian() > 0 {
        let Opt::Number(n) = option else {
            unreachable!("a number of symbols to pay with life");
        };
        s.settle_question();
        let n = n.to_u8_saturating();
        return pay_with_life(s, t, sink, player, slot, remaining, n);
    }
    let paying = paying_rest(s, t, slot, &remaining);
    let remaining = face_down::pay_mana(s, t, sink, player, remaining, option, paying)?;
    if remaining.is_zero() {
        s.settle_question();
        finish(s, t, sink, player, slot)
    } else {
        s.ask(Pending::PlottingTop {
            player,
            slot,
            remaining,
        });
        Ok(())
    }
}

/// Exiles the card paid for, and it becomes plotted. A mana ability that paid may have moved it
/// from the library, and it is then not the card that was plotted (see CR 400.7).
fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
) -> Result<(), Full> {
    if s.object(slot).zone() != Zone::Library {
        return Ok(());
    }
    let Some(card) = s.card_behind(slot) else {
        return Ok(());
    };
    let mut game = Game::new(s, t, sink);
    exile::exile(&mut game, player, Bitboard::single(slot))?;
    let object = game.state.object_ref(slot);
    let owner = game.state.object(slot).owner().unwrap_or(player);
    permit::plot(&mut game, card, object, owner)
}
