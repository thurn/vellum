//! A permanent that enters only if its controller pays a cost ([`Rewrite::EntersUnless`]):
//! "If this artifact would enter, you may discard a land card instead. If you do, put this
//! artifact onto the battlefield. If you don't, put it into its owner's graveyard."
//!
//! The replacement is the permanent's own and modifies how it enters, so its choice is made
//! before it enters, as every such choice is (see [CR 614.12a]): "If a replacement effect that
//! modifies how a permanent enters the battlefield requires a choice, that choice is made
//! before the permanent enters the battlefield." It is asked once the move's other
//! replacements have applied ([`paying_to_enter`]), and the cost is paid at once, before any
//! object of the batch moves. A permanent whose cost is not paid is put into its owner's
//! graveyard instead, a move that meets its own replacement effects, and it never enters, so
//! nothing sees it enter (see [CR 614.6]): "If an event is replaced, it never happens."
//!
//! A land that is played asks before the move instead (`casting::land`), where its
//! controller pays or declines in [`crate::state::Pending::EnterPaying`].
//!
//! Implements: none. Asks for and pays the cost of a replacement of the parent module's kind.
//!
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a
//! [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146

use vellum_kernel::query::Copiable;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Move, answer, entering_values, selected_copy};
use crate::bitboard::Bitboard;
use vellum_card::{Amount, Players};

use crate::card::{
    AbilityIx, Chosen, CostAction, CostPart, Measure, Part, Prompt, Purpose, Replaced, Rewrite,
};
use crate::casting::parts;
use crate::continuous::layers;
use crate::continuous::rule_change::life_can_fall;
use crate::decision::{Choice, Decision, DecisionKind, OPTIONS, Opt, collapse};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret::amount_for;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{Entry, Sink};
use crate::state::{AbilityMask, CounterKind, State, Zone};
use crate::table::GameTable;

/// The most life whose amounts one decision lists.
const LISTED_LIFE: u16 = 128;

/// The cost an "enters only if paid" replacement of the object in `slot` asks as it enters
/// as `entry` says, as a copy of `copied` if it chose one, with whether paying is optional.
/// `None` when it has none, or would not keep it on the battlefield
/// ([`layers::lost_entering`]).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
pub(crate) fn cost_to_enter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<(&'static CostPart, bool)>, Full> {
    let face = entering_values(s, t, slot, entry, copied).face(t);
    let Some((n, cost, may, ability)) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::EntersUnless { cost, may }) => Some((n, cost, may, a)),
            _ => None,
        }
    }) else {
        return Ok(None);
    };
    let lost = layers::lost_entering(s, t, slot, entry, face, copied)?;
    let paid = !lost.contains(AbilityIx::new(n));
    if paid {
        crate::coverage::hit(ability);
    }
    Ok(paid.then_some((cost, may)))
}

/// The objects the cost to enter of the permanent spell in `slot` takes, for naming them in
/// the question that asks it ("Discard a land card?"). `None` when it has no such cost.
#[must_use]
pub fn entering_cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<(CostAction, &'static Chosen)> {
    let (cost, _) = cost_to_enter(s, t, slot, Entry::default(), None).ok()??;
    cost.paid_to_enter()
}

/// The action and the objects of `cost`, which the card table accepted as one paid as a
/// permanent enters, and how many objects pay it, where `x` is the X of the spell that becomes the
/// permanent and 0 for any other (see [CR 107.3m]): "If an object's enters-the-battlefield triggered
/// ability or replacement effect refers to X, and the spell that became that object as it resolved
/// had a value of X chosen for any of its costs, the value of X for that ability is the same as the
/// value of X for that spell, although the value of X for that permanent is 0."
///
/// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
fn parts_of(cost: &CostPart, x: u32) -> (CostAction, &Chosen, u32) {
    let Some((action, chosen)) = cost.paid_to_enter() else {
        unreachable!("the card table refuses any other cost to enter")
    };
    let n = if let Measure::Count(n) = chosen.measure {
        u32::from(n)
    } else if chosen.measure == Measure::ExactlyX {
        x
    } else {
        unreachable!("a cost to enter pays with a number of objects")
    };
    (action, chosen, n)
}

/// The objects `player` may pay `cost` with for the object in `slot`, or `None` when there
/// are too few to pay it all (see CR 118.3: "A player can't pay a cost without having the
/// necessary resources to pay it fully."). A cost of X objects is paid with `x` of them. None of
/// `entering`, the objects that enter with it, can pay (see [CR 614.13a]): "You can't choose the
/// object that will become that permanent or any other object entering or leaving any zone at the
/// same time that object is entering."
///
/// [CR 614.13a]: https://yawgatog.com/resources/magic-rules/#R61413a
pub(crate) fn payable_with<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (slot, entering): (L::Slot, &[L::Slot]),
    cost: &CostPart,
    x: u32,
) -> Option<Bitboard<L::Slot>> {
    let (action, chosen, n) = parts_of(cost, x);
    let mut able = parts::outside_casting(s, t, player, slot, action, chosen);
    able.remove(slot);
    for &other in entering {
        able.remove(other);
    }
    // A stack counts once, because `pick` offers its slot once and takes no token off it.
    (able.one_per_stack().count() >= n).then_some(able)
}

/// Whether to pay a cost to enter, before its picks: a yes or no about the objects `able`
/// that a yes picks among.
pub(crate) fn whether<L: Layout>(
    player: Seat,
    cost: &CostPart,
    able: Bitboard<L::Slot>,
) -> Result<Decision<L>, Full> {
    let (action, chosen, n) = parts_of(cost, 0);
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let prompt = Prompt::new(parts::purpose(action, chosen))
        .most(u16::try_from(n).unwrap_or(u16::MAX))
        .part(Part::Whether);
    Ok(Decision::options(player, DecisionKind::YesNo, list, prompt).about(able))
}

/// One pick of the objects that pay a cost to enter, among `able` less those `picked`.
pub(crate) fn pick<L: Layout>(
    s: &State<L>,
    player: Seat,
    cost: &CostPart,
    able: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    x: u32,
) -> Decision<L> {
    let (action, chosen, n) = parts_of(cost, x);
    let left = n.saturating_sub(picked.one_per_stack().count());
    let prompt = Prompt::new(parts::purpose(action, chosen)).most(u16::try_from(left).unwrap_or(1));
    Decision::objects(
        player,
        DecisionKind::ChooseObject,
        collapse(s, able & !picked),
        prompt,
    )
}

/// Whether `picked` is enough to pay `cost`.
pub(crate) fn enough<L: Layout>(cost: &CostPart, picked: Bitboard<L::Slot>, x: u32) -> bool {
    picked.one_per_stack().count() >= parts_of(cost, x).2
}

/// `player` pays `cost` with `objects` for the permanent in `slot`. The batch of moves under
/// way keeps what its permanents chose until they move, so the payment's own moves, a batch
/// of their own, find none of it. The cost is paid to the permanent's own replacement
/// effect, which is what the events of the payment name as their cause.
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    cost: &CostPart,
    objects: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let (action, chosen, _) = parts_of(cost, 0);
    let values = std::mem::take(&mut sink.chosen);
    let copies = std::mem::take(&mut sink.copies);
    let copied_counters = std::mem::take(&mut sink.copied_counters);
    let exiled = std::mem::take(&mut sink.exiled);
    let secrets = std::mem::take(&mut sink.chosen_secretly);
    let permanents = std::mem::take(&mut sink.chosen_permanents);
    let emblems = std::mem::take(&mut sink.emblems);
    let entered_once = std::mem::take(&mut sink.entered_once);
    let taker = sink.taker.take();
    sink.enter_source(|| s.object_ref(slot));
    let paid = parts::pay_with_all(s, t, sink, action, chosen, player, objects);
    sink.leave();
    sink.chosen = values;
    sink.copies = copies;
    sink.copied_counters = copied_counters;
    sink.exiled = exiled;
    sink.chosen_secretly = secrets;
    sink.chosen_permanents = permanents;
    sink.emblems = emblems;
    sink.entered_once = entered_once;
    sink.taker = taker;
    paid
}

/// "Instead sacrifice each other permanent named [this] you control, then put this land onto
/// the battlefield" ([`Rewrite::SacrificeAllFirst`]), of `m`, a move onto the battlefield: the
/// permanents go before any object of the batch moves, so two that enter at the same time do not
/// see each other. Nothing is asked (see CR 614.1c).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
#[cold]
#[inline(never)]
pub(crate) fn sacrificing_first<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
) -> Result<(), Full> {
    let copied = selected_copy(sink, m.slot);
    let face = entering_values(s, t, m.slot, m.entry, copied).face(t);
    let Some((n, filter, ability)) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::SacrificeAllFirst(filter)) => Some((n, filter, a)),
            _ => None,
        }
    }) else {
        return Ok(());
    };
    if layers::lost_entering(s, t, m.slot, m.entry, face, copied)?.contains(AbilityIx::new(n)) {
        return Ok(());
    }
    crate::coverage::hit(ability);
    let player = super::entering_player(s, m.slot, m.entry.controller);
    let each = CostPart::Chosen(
        CostAction::Sacrifice,
        Chosen {
            zone: Zone::Battlefield,
            filter: *filter,
            other: true,
            // Every one of them goes: the number is only the fewest a cost could name.
            measure: Measure::Count(1),
        },
    );
    let (action, chosen, _) = parts_of(&each, 0);
    let others = parts::outside_casting(s, t, player, m.slot, action, chosen);
    if others.is_empty() {
        return Ok(());
    }
    pay(s, t, sink, m.slot, player, &each, others)
}

/// Applies an "enters only if paid" replacement to `m`, a move onto the battlefield whose
/// other replacements have applied: its controller pays the cost, or the move becomes one to
/// its owner's graveyard. A land being played has paid already (`entry.cost_paid`). The questions
/// are asked through the record of answers ([`answer`]): an optional cost's yes or no, then
/// one pick for each object it takes. A cost that cannot be paid asks nothing. `None` when
/// the object, not paid for, stays where it is: in its owner's graveyard already. Out of
/// line: only a game with a card that chooses as it enters comes here.
#[cold]
#[inline(never)]
pub(crate) fn paying_to_enter<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
    batch: &[L::Slot],
) -> Result<Option<Move<L>>, Full> {
    let copied = selected_copy(sink, m.slot);
    let Some((cost, may)) = cost_to_enter(s, t, m.slot, m.entry, copied)? else {
        return Ok(Some(m));
    };
    let player = super::entering_player(s, m.slot, m.entry.controller);
    let x = u32::try_from(m.entry.x.to_u64()).unwrap_or(u32::MAX);
    if let Some(able) = payable_with(s, t, player, (m.slot, batch), cost, x) {
        let yes = !may || {
            let d = whether(player, cost, able)?;
            d.candidates.option(answer(s, sink, &d)?) == Some(Opt::Yes)
        };
        if yes {
            let mut picked = Bitboard::EMPTY;
            while !enough::<L>(cost, picked, x) {
                let d = pick(s, player, cost, able, picked, x);
                let c = answer(s, sink, &d)?;
                picked.insert(d.candidates.object(c).expect("an object picked"));
            }
            // An X of 0 takes no card, which is nothing exiled.
            if !picked.is_empty() {
                pay(s, t, sink, m.slot, player, cost, picked)?;
            }
            return Ok(Some(m));
        }
    }
    declined(s, t, sink, m)
}

/// The move of a permanent whose cost to enter was not paid: to its owner's graveyard
/// instead, with that move's own replacements applied, or none for a card in that graveyard
/// already. What it chose as it would have entered is forgotten.
pub(crate) fn declined<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    m: Move<L>,
) -> Result<Option<Move<L>>, Full> {
    sink.chosen.retain(|&(p, _)| p != m.slot);
    sink.copies.retain(|copy| copy.copier != m.slot);
    sink.copied_counters.retain(|&(by, ..)| by != m.slot);
    sink.chosen_secretly.retain(|&(by, ..)| by != m.slot);
    sink.chosen_permanents.retain(|&(by, _)| by != m.slot);
    sink.emblems.retain(|&(by, ..)| by != m.slot);
    sink.exiled.retain(|&(by, _)| by != m.slot);
    if m.from == Zone::Graveyard {
        return Ok(None);
    }
    let mut instead = Move {
        to: Zone::Graveyard,
        entry: Entry::default(),
        ..m
    };
    super::moving(s, t, sink, &mut instead, &[])?;
    Ok(Some(instead))
}

/// A land put onto the battlefield asks through the record of answers (see CR 614.12a).
/// The caller already checked the ability as it would exist on the battlefield (see
/// CR 614.12). Losing abilities only in the graveyard does not prevent payment.
/// Pay before the next choice in the batch so the same life cannot be spent twice
/// (see CR 119.4, "the payment is subtracted from their life total").
#[cold]
#[inline(never)]
pub(super) fn pay_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    entry: Entry<L>,
    player: Seat,
    amount: u8,
) -> Result<bool, Full> {
    let pay = if let Some(paid) = entry.pay_life {
        paid
    } else {
        let Some(n) = super::life_to_enter(s, t, slot, entry)? else {
            return Ok(false);
        };
        if !life::can_pay(s, t, player, n) {
            return Ok(false);
        }
        // Outside a run that can pause the first option is taken. Never spend
        // life without the controller's consent.
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::No)?;
        options.push(Opt::Yes)?;
        let prompt = Prompt::new(Purpose::PayLife).count(u16::from(n));
        let d = Decision::options(player, DecisionKind::YesNo, options, prompt)
            .about(Bitboard::single(slot));
        d.candidates.option(answer(s, sink, &d)?) == Some(Opt::Yes)
    };
    if pay {
        // The land's own replacement causes the loss, not the spell that put it here.
        sink.enter_source(|| s.object_ref(slot));
        let lost = life::pay(&mut Game::new(s, t, sink), player, L::Life::from(amount));
        sink.leave();
        lost?;
    }
    Ok(pay)
}

/// The question whether `player` has the permanent in `slot` enter tapped to get `count`
/// counters of `kind` ([`Rewrite::EnterTappedForCounters`]), using the entry counter may picker.
pub(super) fn tapped_for_counters_decision<L: Layout>(
    player: Seat,
    slot: L::Slot,
    kind: CounterKind,
    count: u8,
) -> Result<Decision<L>, Full> {
    let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
    options.push(Opt::Yes)?;
    options.push(Opt::No)?;
    let index = CounterKind::ALL
        .iter()
        .position(|&k| k == kind)
        .unwrap_or(0);
    let prompt = Prompt::new(Purpose::EntryCounter)
        .most(u16::try_from(index).unwrap_or(0))
        .count(u16::from(count));
    Ok(
        Decision::options(player, DecisionKind::YesNo, options, prompt)
            .about(Bitboard::single(slot)),
    )
}

/// The optional tapped-entry counter question of the object in `slot` as it enters as `entry`
/// says, if it has one it would keep on the battlefield (see CR 614.12).
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face the permanent enters with (see CR 614.12)"
)]
#[cold]
#[inline(never)]
pub(crate) fn tapped_for_counters_question<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    entry: Entry<L>,
    copied: Option<Copiable<L>>,
) -> Result<Option<Decision<L>>, Full> {
    let face = entering_values(s, t, slot, entry, copied).face(t);
    let Some((n, kind, count)) = (0u8..).zip(face.abilities).find_map(|(n, a)| {
        let r = a.replacement()?;
        match (r.replaces, r.rewrite) {
            (Replaced::ThisEnters, Rewrite::EnterTappedForCounters(kind, count)) => {
                Some((n, kind, count))
            }
            _ => None,
        }
    }) else {
        return Ok(None);
    };
    if layers::lost_entering(s, t, slot, entry, face, copied)?.contains(AbilityIx::new(n)) {
        return Ok(None);
    }
    let player = super::entering_player(s, slot, entry.controller);
    tapped_for_counters_decision(player, slot, kind, count).map(Some)
}

/// Asks `player` whether the permanent in `slot` enters tapped for `count` counters of `kind`
/// (see CR 614.1 and see CR 122.1). On Yes, gives `player` those counters during entry even if another
/// effect also has the permanent enter tapped.
#[cold]
#[inline(never)]
pub(super) fn enter_tapped_for_counters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    kind: CounterKind,
    count: u8,
) -> Result<bool, Full> {
    let d = tapped_for_counters_decision(player, slot, kind, count)?;
    let yes = d.candidates.option(answer(s, sink, &d)?) == Some(Opt::Yes);
    if yes {
        sink.enter_source(|| s.object_ref(slot));
        let given = crate::zones::counters::give_player_counters(
            &mut Game::new(s, t, sink),
            player,
            player,
            kind,
            L::Count::from(count),
        );
        sink.leave();
        given?;
    }
    Ok(yes)
}

/// Has `player` lose `amount` life as the permanent in `slot` enters under their control
/// ([`Rewrite::LoseLifeAsEnters`]): a fixed number, or their life total, which is nothing when
/// they have none left (see [CR 119.4]).
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[cold]
#[inline(never)]
pub(super) fn lose_as_enters<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    amount: Amount,
) -> Result<(), Full> {
    let life = s.player(player).life().to_i64();
    let lost = if let Amount::Fixed(n) = amount {
        i64::from(n)
    } else {
        debug_assert!(
            amount == Amount::Life(Players::You),
            "the definition check allows no other amount"
        );
        life
    };
    let lost = L::Life::try_from_i64(lost.max(0)).ok_or(Full::here())?;
    if lost > L::Life::ZERO {
        // The permanent's own replacement causes the loss, not the spell that put it here.
        sink.enter_source(|| s.object_ref(slot));
        let done = life::lose(&mut Game::new(s, t, sink), player, lost);
        sink.leave();
        done?;
    }
    Ok(())
}

/// Has `player` pay any amount of life as the permanent in `slot` enters under their control
/// ([`Rewrite::PayLifeAsEnters`]), and says how much: from none to their life total (see
/// [CR 119.4]): "the player may do so only if their life total is greater than or equal to the amount
/// of the payment". A player who can pay only 0, because they have no life or their life total can't
/// change (see CR 119.8), is not asked. With `most`, they can't pay more than that amount comes to
/// now, before the permanent enters ([`Rewrite::PayLifeAsEntersUpTo`]). The life is paid before the next choice of the batch, as
/// [`pay_life`] pays, so that two permanents entering together can't both take the same life.
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
#[cold]
#[inline(never)]
pub(super) fn pay_any_life<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    most: Option<Amount>,
) -> Result<L::Life, Full> {
    let mut life = s.player(player).life().to_i64();
    if let Some(most) = most {
        life = life.min(amount_for(s, t, slot, player, most)?.into());
    }
    if life <= 0 || !life_can_fall(s, t, player) {
        return Ok(L::Life::ZERO);
    }
    let about = Bitboard::single(slot);
    let paid = if let Ok(most) = u16::try_from(life)
        && most <= LISTED_LIFE
    {
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        for n in 0..=most {
            options.push(Opt::Number(L::Count::from(n.to_le_bytes()[0])))?;
        }
        let prompt = Prompt::pay_any_life(most);
        let d = Decision::options(player, DecisionKind::Mode, options, prompt).about(about);
        match d.candidates.option(answer(s, sink, &d)?) {
            Some(Opt::Number(n)) => n,
            _ => unreachable!("an amount of life among those offered"),
        }
    } else {
        // More amounts than one decision lists, so the player names one.
        let most = L::Count::try_from_u64(life.unsigned_abs()).ok_or(Full::here())?;
        match sink.asking.recorded_number(most) {
            Some(n) => Choice::Number(n).in_range(most).ok_or(Full::here())?,
            None if sink.asking.is_open() => {
                let d = Decision::number_range(player, Prompt::pay_any_life(0), most).about(about);
                return Err(sink.asking.stop(d.after_look(sink.looked)));
            }
            // A run that can't wait for an answer pays nothing.
            None => L::Count::ZERO,
        }
    };
    let paid = L::Life::try_from_i64(paid.to_i64()).ok_or(Full::here())?;
    if paid > L::Life::ZERO {
        // The permanent's own replacement causes the loss, not the spell that put it here.
        sink.enter_source(|| s.object_ref(slot));
        let lost = life::pay(&mut Game::new(s, t, sink), player, paid);
        sink.leave();
        lost?;
    }
    Ok(paid)
}
