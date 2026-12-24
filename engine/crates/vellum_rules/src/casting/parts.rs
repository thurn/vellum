//! Paying the parts of a cost that are not mana (CR 601.2h): what is done to the object the
//! cost is on, and the one step in which a player chooses the objects a part is paid with.
//!
//! Implements: CR 118.1, CR 606.4
//!
//! [CR 118.1](https://yawgatog.com/resources/magic-rules/#R1181): "To pay a cost, a player
//! carries out the instructions specified by the spell, ability, or effect that contains that
//! cost." A cost's parts are data ([`CostPart`]), and a card table holds only the parts paid
//! here (`vellum_kernel`'s `payable`), so every other arm is unreachable.

use crate::bitboard::Bitboard;
use crate::card::{Act, Castings, Chosen, CostAction, CostPart, Face, Measure, Prompt, Purpose};
use crate::decision::{Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::engine::{collapse, collapse_in_order};
use crate::fixed::Full;
use crate::game::Game;
use crate::game::life;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Funds};
use crate::replacement::event::{self, Sink};
use crate::state::{
    CastKind, CastStep, Casting, CounterKind, PayingObjects, Pending, StackEntry, StackItem, State,
    Zone,
};
use crate::table::{Capability, GameTable};
use crate::zones::counters;
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::layout::PaymentCost;

use super::activation_payment::{self, ActivationPayment};
use super::convoke;
use super::costs::{graveyard_start, remember_cost_pick, total_cost};
use super::delve::{DELVE, DELVE_PART, delve_candidates, delve_most, delves};
use super::steps::{finish, pay_mana, top};
use super::waterbend;

mod among;
mod choose;
mod totals;
pub(crate) use totals::{Total, options as total_options, payable as total_payable};
mod decision;
pub(super) use decision::decision;
use decision::{after_delve, end_substitutes, next_substitute, pay_with};
mod eligibility;
mod materials;
mod mill;
mod moving;
mod paid;
mod substitutes;

use substitutes::substitute_options;
mod player_counters;
use player_counters::pay_with_player;
mod removal;
mod source;

pub(in crate::casting) use eligibility::payable_through;
use eligibility::power_of;
pub(super) use eligibility::tap_beside_mana;
pub(crate) use eligibility::{beside_source, candidates, candidates_through, payable, purpose};
pub(crate) use materials::materials_payable;
pub(crate) use mill::can_mill;
pub(crate) use player_counters::{
    counter_parts_fit, counter_payment_fits, pay_player_counter_count, pay_player_counters,
};

pub(super) use source::{pay_removing_source, reveal_activation_source};
use source::{pay_with_granter, pay_with_source, removes};

pub(super) use moving::ordered_parts as ordered;
pub(crate) use moving::pay_with_all;
use paid::keyword_purpose;
pub(super) use paid::{keeps_paid, record_paid};

/// The part at `index` of the cost of the spell or ability `entry`, counting its parts that
/// are not mana from 0 in the order printed; at [`DELVE_PART`], delve's, and convoke's or
/// improvise's at theirs ([`convoke::part`]), and a spell's waterbending at
/// [`waterbend::PART`].
fn part_at<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    index: u8,
) -> Option<&'static CostPart> {
    part_listed(t, entry, index)
}

/// What is paid for the part at some index.
#[derive(Clone, Copy)]
enum Paid {
    /// The part itself, or the part of the alternative chosen of a choice of costs.
    Part(&'static CostPart),
    /// An alternative of mana alone, which the total cost has.
    Mana,
}

/// The part at `index`, with a choice of costs read as the alternative the casting `c` chose
/// ([`super::cost_choice::paid_part`]).
#[inline]
fn part_paid<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    index: u8,
) -> Option<Paid> {
    let part = part_at(t, entry, index)?;
    Some(if matches!(part, CostPart::OneOf(_)) {
        super::cost_choice::paid_part(part, c).map_or(Paid::Mana, Paid::Part)
    } else {
        Paid::Part(part)
    })
}

#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn part_listed<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    index: u8,
) -> Option<&'static CostPart> {
    if index == DELVE_PART {
        return Some(&DELVE);
    }
    if let Some(part) = convoke::part(index) {
        return Some(part);
    }
    if index == waterbend::PART {
        return Some(&waterbend::WATERBEND);
    }
    let index = usize::from(index);
    let StackItem::Spell {
        card, face, costs, ..
    } = entry.item
    else {
        let ability = entry.ability_in(t).expect("an ability's entry");
        return ability.cost().parts().get(index);
    };
    let face = t.def(card).face(face);
    // Most spells cost mana alone.
    if face.additional_cost.is_empty() && costs.is_empty() {
        return None;
    }
    moving::ordered_parts(t, face, costs).nth(index)
}

/// The spell or ability on top of the stack has just been paid for as the casting `c`: if a
/// waterbend cost was part of its total cost, its player waterbends (see CR 701.67c, which
/// [`waterbend`] implements), even if mana alone paid it. Its caller tests first that a card of
/// the game listens for acts.
#[cold]
#[inline(never)]
pub(super) fn waterbent<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let waterbends = (0..DELVE_PART)
        .map_while(|index| part_paid(t, entry, c, index))
        .any(|paid| matches!(paid, Paid::Part(part) if part.is_waterbend()));
    if waterbends {
        crate::stack::trigger::player_acted(s, t, c.player, Act::Waterbends)?;
    }
    Ok(())
}

/// The object the cost of `entry` is on: the spell's card, or the ability's source.
fn itself<L: Layout>(entry: &StackEntry<L>) -> L::Slot {
    let object = entry
        .object()
        .expect("a spell's card or an activated ability's source");
    object.slot
}

/// The part being paid with objects, and what it does to them.
/// Whether the casting `c` at [`CastStep::Objects`] is paying a part with objects, rather than
/// removing counters of any kind from its source ([`removal`]).
pub(super) fn pays_with_objects<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> bool {
    !removal::paying(t, entry, c)
}

pub(super) fn part_being_paid<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> (CostAction, &'static Chosen) {
    match part_paid(t, entry, c, step(c).part) {
        Some(Paid::Part(CostPart::Chosen(action, chosen))) => (*action, chosen),
        Some(Paid::Part(CostPart::Materials(chosen))) => (CostAction::Exile, chosen),
        Some(Paid::Part(CostPart::Choose(_))) => (CostAction::Choose, &choose::ONE),
        _ => unreachable!("a part paid with objects"),
    }
}

/// The objects the part being paid has its payer choose among, if it is one that only chooses.
pub(super) fn chosen_among<L: Layout>(
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<&'static vellum_card::Objects> {
    choose::objects(part_at(t, entry, step(c).part))
}

/// Where the casting at [`CastStep::Objects`], the step every function here but [`pay`] runs
/// in, has got to.
fn step<L: Layout>(c: &Casting<L>) -> PayingObjects<L> {
    let CastStep::Objects(paying) = c.step else {
        unreachable!("a casting paying with objects");
    };
    paying
}

/// `count` objects to pay with, as the [`PayingObjects`] step counts them, or [`Full`] where
/// that is more than it holds: Chord of Calling with an X in the hundreds and as many
/// creatures to convoke it, which only a game in `Large` reaches. Holding fewer would leave the
/// rest of the cost to mana the spell was never checked to have.
fn step_count(count: u64) -> Result<u8, Full> {
    u8::try_from(count).map_err(|_| Full::here())
}

/// The part of an ability's cost paid rather than generic mana, with its place among the
/// parts and the most mana it pays: a number the part says ([`Measure::ForGeneric`]), or the
/// ability's X, `x` ([`Measure::ForGenericX`]). A card table holds no cost with two.
pub(super) fn substitute(
    parts: &'static [CostPart],
    x: u64,
) -> Option<(u8, CostAction, &'static Chosen, u8)> {
    parts.iter().zip(0..).find_map(|(part, index)| match part {
        CostPart::Chosen(action, chosen) => match chosen.measure {
            Measure::ForGeneric(n) => Some((index, *action, chosen, n)),
            // More permanents than a byte counts pay the rest with mana.
            Measure::ForGenericX => {
                Some((index, *action, chosen, u8::try_from(x).unwrap_or(u8::MAX)))
            }
            Measure::Count(_)
            | Measure::TotalPower(_)
            | Measure::ForMana
            | Measure::CardTypes(_)
            | Measure::TotalManaValue(_)
            | Measure::AtLeast(_)
            | Measure::UpTo(_)
            | Measure::ExactlyX => None,
        },
        CostPart::This(_)
        | CostPart::Loyalty(_)
        | CostPart::Life(_)
        | CostPart::LifeFor(_)
        | CostPart::LifeX
        | CostPart::GenericFor(_)
        | CostPart::PayCounters(..)
        | CostPart::OneOf(_)
        | CostPart::DiscardHand
        | CostPart::Mill(_)
        | CostPart::Choose(_)
        | CostPart::Materials(_)
        | CostPart::DiscardAtRandom(_)
        | CostPart::ExileGranter => None,
    })
}

/// Whether `player` has the objects to pay every part of the cost of casting `face` of the
/// card in `slot` with the options `costs`.
pub(super) fn spell_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    // Most faces are cast with no cost but mana.
    if face.additional_cost.is_empty() && costs.is_empty() {
        return Ok(true);
    }
    spell_parts_payable(s, t, player, slot, face, costs)
}

#[cold]
#[inline(never)]
fn spell_parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    if t.can(Capability::LibraryTop)
        && !super::life_for_mana::payable(s, t, player, slot, face, costs)
    {
        return Ok(false);
    }
    if moving::has_moving_parts(t, face, costs) {
        return moving::payable(s, t, player, slot, face, costs);
    }
    let mut has_object_cost = false;
    let mut shares_objects = false;
    for part in face.cost_parts(costs, t.keyed_grants()) {
        let fits = match part {
            CostPart::Chosen(action, chosen) => {
                shares_objects |= has_object_cost;
                has_object_cost = true;
                payable(s, t, player, slot, *action, chosen)
            }
            CostPart::Life(n) => life::can_pay(s, t, player, *n),
            CostPart::PayCounters(kind, _) => counter_parts_fit(s, t, player, *kind, || {
                face.cost_parts(costs, t.keyed_grants())
            }),
            CostPart::Choose(objects) => choose::payable(s, t, player, slot, objects),
            // Some alternative's parts can be paid: its mana is the total cost's
            // ([`super::cost_choice::least_spell_cost`]).
            CostPart::OneOf(alternatives) => alternatives.iter().any(|cost| {
                super::cost_choice::parts_payable(s, t, player, slot, cost, s.words_of(slot))
            }),
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::DiscardHand
            | CostPart::Mill(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::ExileGranter => {
                unreachable!("the card table refuses a spell's cost the engine cannot pay")
            }
        };
        if !fits {
            return Ok(false);
        }
    }
    // An object can pay for only one part. A single part has already found enough objects.
    Ok(!shares_objects || moving::parts_share_enough(s, t, player, slot, face, costs))
}

/// Whether `player` can pay `cost`, paying up to `most` of its generic mana with one of
/// `objects` each rather than with mana (see CR 701.67a), and with none of `exclude`. An object
/// that makes no mana pays first. A source with an activation price may be worth more
/// tapped for the cost directly if the player cannot pay its price.
#[allow(clippy::too_many_arguments)]
pub(super) fn payable_with_substitutes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    most: u8,
    objects: Bitboard<L::Slot>,
    exclude: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> bool {
    let Ok(reduced) = after_free_substitutes(s, t, funds, cost, most, objects, exclude, paying)
    else {
        // The payment scan will widen the game if it needs more sources.
        return true;
    };
    if funds.pays_for(s, t, reduced, exclude, paying) {
        return true;
    }
    // When every generic symbol may be paid by tapping, try each priced source
    // both ways, as for improvise. A waterbend tap (see CR 701.67a) comes
    // after mana abilities are activated (see CR 601.2g), so it cannot pay
    // another source's activation price.
    t.can_either(Capability::PricedMana, Capability::ManaChanges)
        && mana::most_generic(cost) <= u64::from(most)
        && !(objects & s.in_zone(Zone::Battlefield)).is_empty()
        && funds.pays_with_objects(s, t, cost, exclude, paying, objects, |_| 0)
}

#[allow(clippy::too_many_arguments)]
pub(super) fn after_free_substitutes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    most: u8,
    objects: Bitboard<L::Slot>,
    exclude: Bitboard<L::Slot>,
    paying: mana::Paying<L>,
) -> Result<PaymentCost<L>, Full> {
    let sources = funds.sources_for(s, t, paying)?;
    let free = objects & !exclude & !sources;
    // None of these objects is a mana source. Only how many pay generic mana matters.
    let free = u8::try_from(free.count()).unwrap_or(u8::MAX);
    Ok(super::delve::after_delving::<L>(cost, most.min(free)))
}

/// Whether the ability being activated pays its mana before its other costs. An ability that
/// moves a chosen permanent off the battlefield pays its mana first, so that permanent may tap
/// for that mana ([`Cost::moves_chosen`](vellum_card::Cost::moves_chosen)). An ordinary activation cost can remove a spending permission. In a game with
/// that rule, pay the mana of a colored activation first, as the order in [CR 601.2h] permits.
/// Both depend on the game's capabilities, so the same ability can pay in a different order on
/// another table. False when no ability is being activated.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[inline]
pub fn mana_before_parts<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    // The permanent an "Exile [the granter]" cost takes may raise what another source makes,
    // as The Dominion Bracelet's +1/+1 does a creature that taps for its power, so the mana
    // abilities are activated while it is still there (see CR 601.2g).
    if t.can(Capability::ReadsGranter)
        && top(s)
            .ability_in(t)
            .is_some_and(|ability| ability.cost().exiles_granter())
    {
        return true;
    }
    // A card in the hand may make mana, so that mana comes before the hand is discarded.
    if t.can(Capability::HandMana)
        && top(s)
            .ability_in(t)
            .is_some_and(|ability| ability.cost().discards_hand())
    {
        return true;
    }
    activation_payment::needs_planner(t)
        && top(s).ability_in(t).is_some_and(|ability| {
            let cost = ability.cost();
            cost.moves_chosen()
                || (activation_payment::has_rule(t) && activation_payment::mana_before_parts(cost))
        })
}

/// Pays the parts of the cost from the part at `from` on, stopping at
/// one its player chooses objects for ([`CastStep::Objects`]); then turns to what follows
/// them. A spell pays mana first, as does an ability that sacrifices a chosen permanent or
/// uses a spending permission. Other abilities normally pay their parts before their mana. A spell pays
/// sacrifices and discards before the other parts, since they may supply cards to exile.
///
/// [CR 601.2h](https://yawgatog.com/resources/magic-rules/#R6012h): "The player pays the
/// total cost. First, they pay all costs that don't involve random elements or moving objects
/// from the library to a public zone, in any order." The solver never taps a source that pays
/// with itself (`spent_by_entry`). An ability's sacrifice or exile of its own source is still paid after
/// its mana ([`pay_removing_source`]): what other sources make may depend on it, as Reflecting
/// Pool's "any type that a land you control could produce" does on a land that sacrifices
/// itself, and the player may activate those mana abilities first ([CR 601.2g]): "the player
/// then has a chance to activate mana abilities". That is the order the payability check
/// assumes, since it reads the sources with the source still on the battlefield.
///
/// [CR 601.2g]: https://yawgatog.com/resources/magic-rules/#R6012g
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    from: u8,
) -> Result<(), Full> {
    // Paying changes the state, so each read of the entry borrows it anew.
    let mana_paid = c.kind != CastKind::Activation || mana_before_parts(s, t);
    if t.can(Capability::UsesPermanentToCast) && from == 0 && c.kind != CastKind::Activation {
        super::reduced::pay(s, t, sink, &c)?;
    }
    super::phyrexian::pay_life(s, t, sink, &c, from)?;
    let mut index = from;
    while let Some(part) = part_paid(t, top(s), &c, index) {
        // An alternative of mana alone was paid with the mana.
        let Paid::Part(part) = part else {
            index += 1;
            continue;
        };
        match *part {
            CostPart::This(action) if !mana_paid && removes(s, action) => {}
            // Counters of any kind ask which kind where the source has more than one.
            CostPart::This(
                CostAction::RemoveCounter(None) | CostAction::RemoveCounters(None, _),
            ) if removal::removes(t, top(s), index)
                .is_some_and(|n| removal::start(s, c, index, n)) =>
            {
                return Ok(());
            }
            CostPart::This(action) => pay_with_source(s, t, sink, action)?,
            CostPart::Loyalty(n) => {
                // CR 606.4: "The cost to activate a loyalty ability of a permanent is to put
                // on or remove from that permanent a certain number of loyalty counters".
                let source = top(s).object().expect("an activated ability's source");
                let Some(source) = s.permanent(source) else {
                    index += 1;
                    continue;
                };
                let (game, amount) = (&mut Game::new(s, t, sink), n.unsigned_abs());
                if n > 0 {
                    // A cost puts these counters, not an effect, so a replacement of only
                    // the counters an effect puts does not apply.
                    let by = counters::Putter::other(game.state.controller(source.slot()));
                    counters::add(game, source, CounterKind::Loyalty, amount.into(), by)?;
                } else if n < 0 {
                    counters::remove(game, source, CounterKind::Loyalty, amount.into())?;
                }
            }
            CostPart::Chosen(
                action,
                Chosen {
                    measure: Measure::Count(n),
                    ..
                },
            ) if among::removes(action).is_some() => {
                if among::pay_or_ask(s, t, sink, c, index, n)? {
                    return Ok(());
                }
            }
            // The permanent was chosen as X was announced ([`super::x_from_cost`]).
            CostPart::Chosen(CostAction::Sacrifice, ref chosen)
                if t.can(Capability::XTargets) && super::x_from_cost::of_entry(t, top(s)) =>
            {
                super::x_from_cost::pay(s, t, sink, chosen)?;
            }
            CostPart::Chosen(_, chosen) | CostPart::Materials(chosen) => match chosen.measure {
                // A zero count needs no objects. Generic substitutions are paid with mana
                // after the other parts ([`pay_substitutes`]). Harmonize's tap of up to one
                // creature is chosen and paid by its own step ([`super::reduced`]).
                Measure::Count(0)
                | Measure::ForGeneric(_)
                | Measure::ForGenericX
                | Measure::ForMana
                | Measure::UpTo(_) => {}
                // X was announced as the ability was activated; 0 takes nothing.
                Measure::ExactlyX => {
                    let n = step_count(top(s).x.to_u64())?;
                    if n > 0 {
                        ask_for_objects(s, c, index, n);
                        return Ok(());
                    }
                }
                Measure::Count(n)
                | Measure::TotalPower(n)
                | Measure::CardTypes(n)
                | Measure::TotalManaValue(n)
                | Measure::AtLeast(n) => {
                    ask_for_objects(s, c, index, n);
                    return Ok(());
                }
            },
            // One object is chosen, and nothing happens to it ([`choose`]).
            CostPart::Choose(_) => {
                ask_for_objects(s, c, index, 1);
                return Ok(());
            }
            CostPart::PayCounters(..)
            | CostPart::Life(_)
            | CostPart::LifeX
            | CostPart::DiscardHand => pay_with_player(s, t, sink, part)?,
            // Paid after every other part, its mana too ([`mill::pay_last`]).
            CostPart::Mill(_) => {}
            // "Exile The Dominion Bracelet": the permanent that granted the ability, kept as
            // it was activated ([`CostPart::ExileGranter`]).
            CostPart::ExileGranter => pay_with_granter(s, t, sink)?,
            // Ward's effect pays this one itself.
            CostPart::DiscardAtRandom(_) => {
                unreachable!("the card table refuses a random discard as a casting cost")
            }
            // Only an effect asks for an amount of mana or life that it works out.
            CostPart::OneOf(_) | CostPart::LifeFor(_) | CostPart::GenericFor(_) => {
                unreachable!("the card table refuses a cost the engine cannot pay")
            }
        }
        index += 1;
    }
    if mana_paid {
        mill::pay_last(s, t, sink)?;
        finish(s, t, sink, c)
    } else {
        pay_substitutes(s, t, sink, c)
    }
}

/// A spell's own spending prohibition applies while it is being cast. See [CR 101.2]:
/// "When a rule or effect allows or directs something to happen, and another effect states
/// that it can’t happen, the “can’t” effect takes precedence."
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn forbids_mana<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    t.can(Capability::CantSpendMana)
        && entry.spell().is_some()
        && t.def(entry.card()).face(entry.face()).cant_spend_mana()
}

#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(super) fn hit_spending_prohibition<L: Layout>(t: &GameTable, entry: &StackEntry<L>) {
    for ability in t.def(entry.card()).face(entry.face()).abilities {
        if ability.forbids_spending_mana() {
            crate::coverage::hit(ability);
        }
    }
}

/// Turns to the mana of an ability or a spell: first the part of its cost that may be paid
/// rather than generic mana, if it has one and there is a choice to make, then the mana
/// itself. A spell's is delve's, whose cards pay for generic mana of the total cost once it
/// is locked in ([CR 601.2h]): "The player pays the total cost."
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn pay_substitutes<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let found = match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => {
            let face = t.def(card).face(face);
            if delves(s, t, c.player, face) {
                let cards = delve_candidates(s, t, c.player, itself(entry));
                Some((DELVE_PART, delve_most(t, face, costs, cards)))
            } else {
                return next_substitute(s, t, sink, c);
            }
        }
        StackItem::Activated { .. } | StackItem::Triggered { .. } => substitute(
            entry
                .ability_in(t)
                .expect("an ability's entry")
                .cost()
                .parts(),
            entry.x.to_u64(),
        )
        .map(|(part, _, _, most)| (part, most)),
    };
    if let Some((part, most)) = found {
        let count = convoke::payable_count(part, total_cost(s, t, entry, &c)?);
        let left = step_count(count)?.min(most);
        c.step = CastStep::Objects(PayingObjects::start(part, left));
        if left > 0 && !substitute_options(s, t, &c)?.is_empty() {
            s.ask(Pending::Casting(c));
            return Ok(());
        }
        if part == DELVE_PART {
            return after_delve(s, t, sink, c);
        }
    }
    pay_mana(s, t, sink, c)
}

/// Applies an answer to [`CastStep::Objects`]: the object chosen pays, or the kind of counter
/// chosen is removed ([`removal`]), and the part is asked again until it is paid.
pub(super) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    if removal::paying(t, top(s), &c) {
        return removal::perform(s, t, sink, c, option);
    }
    pay_with_object(s, t, sink, c, option, object)
}

/// Asks the player paying for `n` objects, for the cost part numbered `index`.
fn ask_for_objects<L: Layout>(s: &mut State<L>, mut c: Casting<L>, index: u8, n: u8) {
    c.step = CastStep::Objects(PayingObjects::start(index, n));
    s.ask(Pending::Casting(c));
}

/// Taps one creature for a part measured in total power, as crewing or saddling does, and
/// returns the power still needed. See CR 702.122b: "A creature 'crews a Vehicle' when it's
/// tapped to pay the cost to activate a Vehicle's crew ability." The power left floors at 0
/// once met.
fn pay_with_power<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    action: CostAction,
    slot: L::Slot,
    left: u8,
) -> Result<u8, Full> {
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let power = power_of(s, slot);
    pay_with(s, t, sink, action, slot)?;
    crate::stack::trigger::tapped_for_mount(s, t, slot)?;
    Ok(left - u8::try_from(power.min(u64::from(left))).expect("bounded by the remaining cost"))
}

/// Applies an answer to [`CastStep::Objects`] for a part paid with objects.
fn pay_with_object<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    option: Option<Opt<L>>,
    object: Option<L::Slot>,
) -> Result<(), Full> {
    let (action, chosen) = part_being_paid(t, top(s), &c);
    if let Some(kind) = among::removes(action) {
        let slot = object.expect("a permanent to take a counter from");
        return among::perform(s, t, sink, c, kind, slot);
    }
    let mut paying = step(&c);
    match chosen.measure {
        Measure::CardTypes(_) | Measure::TotalManaValue(_) => {
            return totals::perform(s, t, sink, c, option);
        }
        Measure::ForGeneric(_) | Measure::ForGenericX | Measure::ForMana => {
            // See CR 701.67a: "you may tap an untapped artifact or creature you control rather
            // than pay that mana." see CR 702.66a: "you may exile a card from your graveyard
            // rather than pay that mana." The cards stay in the graveyard until the last is
            // chosen, then go to exile at once ([`end_substitutes`]).
            let convokes = chosen.measure == Measure::ForMana;
            match option {
                // See CR 702.51a: "you may tap an untapped creature of that color you control
                // rather than pay that mana."
                Some(Opt::Mana { slot, color }) if convokes => {
                    convoke::pay_with(
                        s,
                        t,
                        sink,
                        &mut c,
                        slot,
                        Some(convoke::Symbol::Color(color.index())),
                    )?;
                    paying.left -= 1;
                }
                Some(Opt::ConvokeHybrid { slot, pair }) if convokes => {
                    convoke::pay_with(
                        s,
                        t,
                        sink,
                        &mut c,
                        slot,
                        Some(convoke::Symbol::Hybrid(pair)),
                    )?;
                    paying.left -= 1;
                }
                Some(Opt::Object(slot)) if convokes => {
                    convoke::pay_with(s, t, sink, &mut c, slot, None)?;
                    paying.left -= 1;
                }
                Some(Opt::Mana { slot, color }) => {
                    if let Some(permanent) = s.permanent_at(slot) {
                        mana::activate(s, t, sink, permanent, color)?;
                    }
                }
                Some(Opt::Object(slot)) => {
                    if action == CostAction::Exile {
                        remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
                    } else {
                        let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
                        pay_with(s, t, sink, action, slot)?;
                    }
                    c.substituted += 1;
                    paying.left -= 1;
                }
                _ => {
                    c.step = CastStep::Objects(paying);
                    return end_substitutes(s, t, sink, c);
                }
            }
            c.step = CastStep::Objects(paying);
            crate::continuous::layers::refresh(s, t, sink)?;
            if substitute_options(s, t, &c)?.is_empty() {
                return end_substitutes(s, t, sink, c);
            }
            s.ask(Pending::Casting(c));
            return Ok(());
        }
        Measure::TotalPower(_) => {
            let slot = object.expect("an object to pay with");
            paying.left = pay_with_power(s, t, sink, action, slot, paying.left)?;
        }
        Measure::Count(_) | Measure::AtLeast(_) | Measure::UpTo(_) | Measure::ExactlyX => {
            // CR 601.2h: "The player pays the total cost." The cards stay where they are
            // until the last is chosen, then move at once ([`pay_with_all`]).
            let slot = object.expect("an object to pay with");
            let materials = materials::is_materials(part_at(t, top(s), paying.part));
            if chosen.zone == Zone::Graveyard && s.object(slot).zone() == Zone::Graveyard {
                remember_cost_pick(s.graveyard(c.player), &mut paying, slot);
            } else {
                let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
                paying.chosen.insert(slot);
            }
            paying.left -= 1;
            if paying.left == 0 && materials {
                let source = top(s).object().expect("a craft ability's source");
                materials::pay(s, t, sink, c.player, source, paying.chosen)?;
                paying.chosen = Bitboard::EMPTY;
            } else if paying.left == 0 {
                if keeps_paid(t, top(s), action) {
                    record_paid(s, t, sink, action, paying.chosen)?;
                }
                pay_with_all(s, t, sink, action, chosen, c.player, paying.chosen)?;
                paying.chosen = Bitboard::EMPTY;
            }
        }
    }
    if paying.left == 0 && !matches!(chosen.measure, Measure::ForGeneric(_)) {
        return pay(s, t, sink, c, paying.part + 1);
    }
    c.step = CastStep::Objects(paying);
    s.ask(Pending::Casting(c));
    Ok(())
}
