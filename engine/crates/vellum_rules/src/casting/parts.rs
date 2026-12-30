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
use crate::card::{
    Ability, Castings, Chosen, Cost, CostAction, CostPart, Face, Measure, Prompt, Purpose,
};
use crate::continuous::ability_cost;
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
    CastKind, CastStep, Casting, CounterKind, PayingObjects, Pending, RuleKind, StackEntry,
    StackItem, State, Zone,
};
use crate::table::{Capability, GameTable};
use crate::zones::counters;
use vellum_kernel::UnsignedNumber as _;

use super::activation_payment::{self, ActivationPayment};
use super::convoke;
use super::costs::{graveyard_start, remember_cost_pick, total_by_symbol, total_cost};
use super::delve::{DELVE, DELVE_PART, delve_candidates, delve_most, delves};
use super::splice;
use super::steps::{finish, pay_mana, top};
use super::waterbend;

mod acts;
mod attacked;
pub(crate) use acts::raise_foraged;
pub(super) use acts::{foraged, sacrificed, waterbent};
mod among;
pub(in crate::casting) use among::{most_x, x_covers as among_counters_x_covers};
mod beam_up;
mod behold;
pub(crate) use behold::part_payable as behold_payable;
pub use behold::{beheld_now, exiles_what_is_beheld};
mod choose;
mod totals;
pub(crate) use totals::{Offers, Total, options as total_options, payable as total_payable};
mod decision;
pub(super) use decision::decision;
use decision::{after_delve, next_substitute, pay_with};
mod crew;
mod different_names;
mod eligibility;
pub(crate) mod escalate;
mod exact_total;
pub use exact_total::exact_total_being_paid;
pub(super) use exact_total::{reaches as reaches_total, totals as exact_totals};
pub(in crate::casting) mod graveyard;
pub(crate) mod graveyard_top;
pub(in crate::casting) mod half_up;
pub(in crate::casting) mod kept;
pub(crate) use loyalty::loyalty_removed;
use loyalty::{change_loyalty, loyalty_added_to_top};
mod loyalty;
mod materials;
mod mill;
mod moving;
mod object_picks;
mod opponent;
pub(crate) use opponent::payable as life_given_payable;
mod paid;
pub(in crate::casting) mod paid_card;
mod random_discard;
mod substitutes;

use substitutes::substitute_options;
pub(super) use substitutes::{
    after_free_substitutes, after_tapping_one, payable_with_substitutes, substitute,
};
pub(super) use unspendable::{forbids_mana, hit_spending_prohibition};
mod player_counters;
pub(crate) mod process;
use player_counters::pay_with_player;
mod removal;
mod same_name;
mod shared_card_type;
mod shared_color;
pub(super) mod shared_type;
mod source;
pub(in crate::casting) mod squad;
pub(in crate::casting) mod unattach_from_source;
mod unspendable;

pub(in crate::casting) use eligibility::payable_through;
pub(super) use eligibility::{
    SourceStatus, announced, power_purpose, tap_beside_mana, untap_payable, x_objects_fit,
};
pub(crate) use eligibility::{
    beside_source, candidates, candidates_through, outside_casting, payable, purpose,
};
pub use materials::choosing_materials;
pub(in crate::casting) use materials::link_activation;
pub(crate) use materials::materials_payable;
pub(crate) use mill::can_mill;
pub(super) use moving::x_payable;
pub(crate) use player_counters::{
    counter_parts_fit, counter_payment_fits, pay_player_counter_count, pay_player_counters,
};

pub(super) use source::{keep_watched_source, pay_removing_source, reveal_activation_source};
use source::{pay_with_granter, pay_with_source, removes, reveal_choice};

pub(in crate::casting) use crew::has_crew;
pub use crew::may_tap_more;
pub(crate) use moving::pay_with_all;
use paid::keyword_purpose;
pub(crate) use paid::pays_offered_sacrifice;
pub(super) use paid::{casualty_x, keeps_paid, record_paid};

/// The part at `index` of the cost of the spell or ability `entry`, counting its parts that
/// are not mana from 0 in the order printed; at [`DELVE_PART`], delve's, and convoke's or
/// improvise's at theirs ([`convoke::part`]), and a spell's waterbending at
/// [`waterbend::PART`].
fn part_at<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    index: u8,
) -> Option<&'static CostPart> {
    part_listed(s, t, entry, index)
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
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
    index: u8,
) -> Option<Paid> {
    let part = part_at(s, t, entry, index);
    if c.pays_nothing() {
        // {0} replaces a cycling cost, and the card is discarded all the same (see CR 702.29a).
        if !entry.ability_in(t).is_some_and(Ability::is_cycling) {
            return None;
        }
        return part.map(|part| {
            if matches!(part, CostPart::This(CostAction::Discard)) {
                Paid::Part(part)
            } else {
                Paid::Mana
            }
        });
    }
    let part = part?;
    Some(if matches!(part, CostPart::OneOf(_)) {
        super::cost_choice::paid_part(part, c).map_or(Paid::Mana, Paid::Part)
    } else {
        Paid::Part(part)
    })
}

#[allow(clippy::disallowed_methods, reason = "the face being cast")]
fn part_listed<L: Layout>(
    s: &State<L>,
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
    if escalate::is(index) {
        return escalate::listed(t, entry);
    }
    if squad::is(index) {
        return squad::listed(t, entry);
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
    let slot = itself(entry);
    if splice::no_cost_parts(s, t, slot, face, costs) {
        return None;
    }
    let part = moving::ordered_parts(s, t, slot, face, costs).nth(index)?;
    Some(graveyard::with_targets(part, entry.x.to_u8_saturating()))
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
/// choosing an opponent ([`opponent`]), removing counters of any kind from its source ([`removal`]) or beholding ([`behold`]).
pub(super) fn pays_with_objects<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> bool {
    !removal::paying(s, t, entry, c)
        && behold::being_beheld(s, t, entry, c).is_none()
        && opponent::gains(s, t, entry, c).is_none()
}

pub(super) fn part_being_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> (CostAction, &'static Chosen) {
    match part_paid(s, t, entry, c, step(c).part) {
        Some(Paid::Part(CostPart::Chosen(action, chosen))) => {
            (announced(*action, entry.x.to_u8_saturating()), chosen)
        }
        Some(Paid::Part(CostPart::Materials(chosen))) => (CostAction::Exile, chosen),
        Some(Paid::Part(CostPart::Choose(_))) => (CostAction::Choose, &choose::ONE),
        _ => unreachable!("a part paid with objects"),
    }
}

/// The objects the part being paid has its payer choose among, if it is one that only chooses.
pub(super) fn chosen_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
    c: &Casting<L>,
) -> Option<&'static vellum_card::Objects> {
    choose::objects(part_at(s, t, entry, step(c).part))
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

/// Whether `player` has the objects to pay every part of the cost of casting `face` of the
/// card in `slot` with the options `costs`.
#[inline]
pub(super) fn spell_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    if t.can(Capability::CostedModes) && !escalate::payable(s, t, player, slot, face, costs)? {
        return Ok(false);
    }
    other_parts_payable(s, t, player, slot, face, costs)
}

/// [`spell_payable`] for every part but escalate's ([`escalate`]).
#[inline]
fn other_parts_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    // A cast for life uses the same free option or a granted life-for-mana-value option (see CR 119.4).
    if (costs.is_free() || super::life_for_mana::is_granted(t, costs))
        && life_unpayable(s, t, player, slot, face, costs)
    {
        return Ok(false);
    }
    if splice::no_cost_parts(s, t, slot, face, costs) {
        return Ok(true);
    }
    spell_parts_payable(s, t, player, slot, face, costs)
}

/// Whether a spell cast for life in place of its mana cost costs more life than `player` can pay
/// (see CR 119.4). Out of line, so that [`other_parts_payable`] is small enough to compile into
/// the check of every spell's cost.
#[cold]
#[inline(never)]
fn life_unpayable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    super::life_for_mana::in_game(t)
        && !super::life_for_mana::payable(s, t, player, slot, face, costs)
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
    // The permanent that settles X is compared with its own. It is the face's whole additional
    // cost, so what is left to check is what the casting options add, as escape does.
    if t.can(Capability::XTargets) && super::x_from_cost::settles(face, costs, t.keyed_grants()) {
        let bare = Face {
            additional_cost: &[],
            ..*face
        };
        // The part of an alternative cost is the whole of that option, the one its face lists.
        // What other options add, as retrace does, is still to be paid.
        let others = if face.additional_cost.is_empty() {
            costs.without(0)
        } else {
            costs
        };
        return Ok(
            super::x_from_cost::spell_part_payable(s, t, player, slot, (face, costs))
                && other_parts_payable(s, t, player, slot, &bare, others)?,
        );
    }
    if moving::has_moving_parts(s, t, slot, face, costs) {
        return moving::payable(s, t, player, slot, face, costs, 0);
    }
    let mut has_object_cost = false;
    let mut shares_objects = false;
    for part in splice::cost_parts(s, t, slot, face, costs) {
        let part = if part.is_evidence_of_targets() {
            graveyard::with_targets(part, graveyard::targets_evidence(s, slot))
        } else {
            part
        };
        let fits = match part {
            CostPart::Chosen(action, chosen) => {
                shares_objects |= has_object_cost;
                has_object_cost = true;
                payable(s, t, player, slot, *action, chosen)
            }
            CostPart::Behold(_) | CostPart::BeholdAndExile(_) | CostPart::BeholdMany { .. } => {
                behold::part_payable(s, t, player, slot, part, s.words_as_spell(slot))
            }
            CostPart::Life(n) => life::can_pay_to_cast(s, t, player, *n),
            CostPart::ExileTopOfGraveyard { .. } => {
                shares_objects |= has_object_cost;
                has_object_cost = true;
                let words = s.words_as_spell(slot);
                graveyard_top::cards(s, t, player, Some(slot), part, &words).is_some()
            }
            // X may be 0 (see CR 119.4b): "Players can always pay 0 life, no matter what their
            // (or their team’s) life total is". The X offered later stops at the caster's life
            // ([`super::x_options`]).
            CostPart::LifeX
            // The total mana already includes this amount (see CR 601.2f).
            | CostPart::ManaForOthersInGraveyard(_)
            // The total mana says it for the X announced later ([`super::costs`]).
            | CostPart::SpendOnlyOnX(_)
            // X may be 0; the X offered later stops at the hand ([`x_objects_fit`]).
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            // An empty hand is discarded too (see CR 701.9a).
            | CostPart::DiscardHand
            | CostPart::TargetOpponentDraws(_) => true,
            CostPart::PayCounters(kind, _) => counter_parts_fit(s, t, player, *kind, || {
                splice::cost_parts(s, t, slot, face, costs)
            }),
            CostPart::Choose(objects) => choose::payable(s, t, player, slot, objects),
            CostPart::DiscardAtRandom(n) => random_discard::covers(s, player, slot, (*n).into()),
            CostPart::OpponentGainsLife(_) | CostPart::EachOtherPlayerGainsLife(_) => opponent::payable(s, t, player, part),
            // Some alternative's parts can be paid: its mana is the total cost's
            // ([`super::cost_choice::spell_refusal`]).
            CostPart::OneOf(alternatives) => (alternatives.iter())
                .any(|cost| alternative_payable(s, t, player, slot, face, costs, cost)),
            CostPart::This(_)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::LifeFor(_)
            | CostPart::GenericFor(_)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::Materials(_)
            | CostPart::ItsManaCost
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_) => {
                unreachable!("the card table refuses a spell's cost the engine cannot pay")
            }
        };
        if !fits {
            return Ok(false);
        }
    }
    // An object can pay for only one part. A single part has already found enough objects.
    Ok(!shares_objects || moving::parts_share_enough(s, t, player, slot, face, costs, None))
}

/// Whether `player` has what it takes to pay the parts of `cost`, an alternative of the choice
/// of costs of `face`, together with the other parts of casting the card in `slot`.
pub(super) fn alternative_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    cost: &'static Cost,
) -> bool {
    super::cost_choice::parts_payable(s, t, player, slot, cost, s.words_as_spell(slot))
        && moving::parts_share_enough(s, t, player, slot, face, costs, Some(cost))
}

/// Whether the ability being activated pays its mana before its other costs. An ability that
/// moves a chosen permanent off the battlefield pays its mana first, so that permanent may tap
/// for that mana ([`activation_payment::takes_objects`]), and so does one that untaps chosen
/// permanents, which may be ones tapped for that mana. An ordinary activation cost can remove a spending permission. In a game with
/// that rule, pay the mana of a colored activation first, as the order in [CR 601.2h] permits.
/// Both depend on the game's capabilities, so the same ability can pay in a different order on
/// another table. False when no ability is being activated.
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
#[inline]
pub fn mana_before_parts<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    // The permanent that a cost exiles, taps or sacrifices because it granted the ability
    // ([`CostPart::Granter`]) may raise what another source makes, as The Dominion
    // Bracelet's +1/+1 does a creature that taps for its power, so the mana abilities are activated while it is still there (see CR 601.2g).
    if t.can(Capability::ReadsGranter)
        && top(s)
            .ability_in(t)
            .is_some_and(|ability| ability.cost().takes_granter())
    {
        return true;
    }
    // A card in the hand may make mana, or a mana ability may take it, so that mana comes before the
    // hand is discarded.
    if t.can_either(Capability::HandMana, Capability::CardOutlet)
        && top(s)
            .ability_in(t)
            .is_some_and(|ability| ability.cost().discards_hand())
    {
        return true;
    }
    // A pick of a face-down pile in exile becomes a random card of it, which is seen as it moves
    // (see CR 406.4): "the chosen card isn't revealed until after that cost is fully paid."
    if t.can(Capability::ProcessesExiled)
        && (top(s).ability_in(t))
            .is_some_and(|ability| ability.cost().parts().iter().any(CostPart::processes))
    {
        return true;
    }
    // A card chosen for its mana cost is exiled before a mana ability could take it, and an
    // attached permanent chosen to unattach is unattached before mana abilities can move it.
    if paid_card::of_entry(t, top(s)) || unattach_from_source::of_entry(t, top(s)) {
        return false;
    }
    activation_payment::needs_planner(t)
        && top(s).ability_in(t).is_some_and(|ability| {
            let cost = ability.cost();
            activation_payment::takes_objects(t, cost)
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
#[allow(
    clippy::too_many_lines,
    reason = "one exhaustive match, an arm per kind of cost part"
)]
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut c: Casting<L>,
    from: u8,
) -> Result<(), Full> {
    // Paying changes the state, so each read of the entry borrows it anew.
    let mana_paid = c.kind != CastKind::Activation || mana_before_parts(s, t);
    if t.can(Capability::UsesPermanentToCast) && from == 0 && c.kind != CastKind::Activation {
        super::reduced::pay(s, t, sink, &mut c)?;
    }
    if t.can(Capability::SecretChoices) && from == 0 && mana_paid && c.kind == CastKind::Activation
    {
        reveal_choice(s, t, sink)?;
    }
    super::phyrexian::pay_life(s, t, sink, &c, from)?;
    if from == 0 && c.free() && t.can(Capability::PlayerCounters) {
        super::counters_for_mana::pay(s, t, sink)?;
    }
    let mut index = from;
    while let Some(part) = part_paid(s, t, top(s), &c, index) {
        // An alternative of mana alone was paid with the mana.
        let Paid::Part(part) = part else {
            index += 1;
            continue;
        };
        match *part {
            CostPart::This(action) if !mana_paid && removes(s, t, action) => {}
            // "Sacrifice this creature and any number of other creatures": it goes with them.
            CostPart::This(CostAction::Sacrifice) if object_picks::takes_source_too(t, top(s)) => {}
            // Counters of any kind ask which kind where the source has more than one.
            CostPart::This(
                CostAction::RemoveCounter(None) | CostAction::RemoveCounters(None, _),
            ) if removal::removes(s, t, top(s), &c, index)
                .is_some_and(|n| removal::start(s, c, index, n)) =>
            {
                return Ok(());
            }
            CostPart::This(action) => pay_with_source(s, t, sink, action)?,
            // CR 606.4: "The cost to activate a loyalty ability of a permanent is to put on or
            // remove from that permanent a certain number of loyalty counters". What is added to
            // that cost is combined with it (see CR 606.5), so one change pays both.
            CostPart::Loyalty(n) => {
                let total = i64::from(n).saturating_add(loyalty_added_to_top(s, t));
                change_loyalty(s, t, sink, total)?;
            }
            // X was announced as the ability was activated, and is no more than its counters
            // and what is added.
            CostPart::LoyaltyX => {
                let added = loyalty_added_to_top(s, t);
                if added == 0 {
                    let action = CostAction::RemoveCounters(
                        Some(CounterKind::Loyalty),
                        vellum_card::Removed::X,
                    );
                    pay_with_source(s, t, sink, action)?;
                } else {
                    let x = i64::try_from(top(s).x.to_u64()).unwrap_or(i64::MAX);
                    change_loyalty(s, t, sink, added.saturating_sub(x))?;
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
            CostPart::Chosen(
                action,
                Chosen {
                    measure: Measure::ExactlyX,
                    ..
                },
            ) if among::removes(action).is_some() => {
                let x = u8::try_from(top(s).x.to_u64()).unwrap_or(u8::MAX);
                if among::pay_or_ask(s, t, sink, c, index, x)? {
                    return Ok(());
                }
            }
            // The card was chosen first of all, since the total cost holds its mana cost.
            CostPart::Chosen(action, ref chosen) if paid_card::of_entry(t, top(s)) => {
                paid_card::pay(s, t, sink, action, chosen)?;
            }
            // "Blight 0" changes nothing, whichever creature is chosen, so none is asked for.
            CostPart::Chosen(CostAction::PutXCounters(_), _) if top(s).x.to_u64() == 0 => {}
            // The object was chosen as X was announced ([`super::x_from_cost`]).
            CostPart::Chosen(action, ref chosen)
                if t.can(Capability::XTargets)
                    && super::x_from_cost::of_entry(t, top(s))
                    && super::x_from_cost::part_of(t, top(s))
                        .is_some_and(|(own, part)| own == action && part == chosen) =>
            {
                super::x_from_cost::pay(s, t, sink, action, chosen)?;
            }
            // "Sacrifice all creatures you control", which leaves nothing to choose, and
            // "sacrifice any number of creatures" where there is none to sacrifice.
            CostPart::Chosen(
                action,
                ref chosen @ Chosen {
                    measure: measure @ (Measure::All | Measure::AtLeast(0)),
                    ..
                },
            ) if measure == Measure::All
                || top(s).object().is_some_and(|spell| {
                    candidates(s, t, c.player, spell.slot, action, chosen).is_empty()
                }) =>
            {
                object_picks::take_every(s, t, sink, &c, index, (action, chosen))?;
            }
            // "Sacrifice up to three permanents", asked where there is one to sacrifice.
            CostPart::Chosen(
                action @ CostAction::Sacrifice,
                ref chosen @ Chosen {
                    measure: Measure::UpTo(n),
                    ..
                },
            ) => {
                if top(s).object().is_some_and(|source| {
                    !candidates(s, t, c.player, source.slot, action, chosen).is_empty()
                }) {
                    ask_for_objects(s, c, index, n);
                    return Ok(());
                }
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
                Measure::All => unreachable!("taken above"),
                // Evidence 0, of a spell with no target or of targets that are worth 0, is
                // collected with no card (see CR 701.59a).
                Measure::TotalManaValue(0) => {
                    let none = Bitboard::EMPTY;
                    pay_with_all(s, t, sink, CostAction::Exile, &chosen, c.player, none)?;
                }
                Measure::TargetsManaValue => {
                    unreachable!("read as evidence of the X the spell keeps")
                }
                // X was announced or a half counted before the mana was paid; 0 takes nothing.
                Measure::ExactlyX | Measure::HalfUp => {
                    let n = step_count(top(s).x.to_u64())?;
                    if n > 0 {
                        ask_for_objects(s, c, index, n);
                        return Ok(());
                    }
                }
                // X was announced too, and even 0 takes an object.
                Measure::TotalManaValueX => {
                    let n = step_count(top(s).x.to_u64())?;
                    ask_for_objects(s, c, index, n);
                    return Ok(());
                }
                // One of each kind, all chosen before any moves.
                Measure::EachOf(kinds) => {
                    let n = u8::try_from(kinds.len()).unwrap_or(u8::MAX);
                    ask_for_objects(s, c, index, n);
                    return Ok(());
                }
                Measure::Count(n)
                | Measure::TotalPower(n)
                | Measure::CardTypes(n)
                | Measure::TotalManaValue(n)
                | Measure::ManaSymbols(n, _)
                | Measure::AtLeast(n)
                | Measure::DifferentNames(n)
                | Measure::SameName(n)
                | Measure::SharedColor(n)
                | Measure::SharedCardType(n)
                | Measure::SharedCreatureType(n) => {
                    ask_for_objects(s, c, index, n);
                    return Ok(());
                }
            },
            // Objects are chosen, and at most exiled ([`choose`], [`behold`]).
            CostPart::Choose(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => {
                behold::ask(s, c, index, part);
                return Ok(());
            }
            CostPart::PayCounters(..)
            | CostPart::PayCountersX(_)
            | CostPart::Life(_)
            | CostPart::LifeX
            | CostPart::LifeFor(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand => pay_with_player(s, t, sink, part)?,
            CostPart::ExileTopOfGraveyard { .. } => graveyard_top::pay(s, t, sink, part)?,
            CostPart::OpponentGainsLife(n) => {
                if opponent::pay_or_ask(s, t, sink, c, index, n)? {
                    return Ok(());
                }
            }
            CostPart::EachOtherPlayerGainsLife(n) => opponent::give_each(s, t, sink, c.player, n)?,
            CostPart::TargetOpponentDraws(_) => {
                unreachable!("TargetOpponentDraws is paid only as part of an unless cost")
            }
            // Paid after every other part, its mana too ([`mill::pay_last`],
            // [`random_discard::pay_last`]), and paid with the mana of the total cost
            // ([`super::own_mana_cost`]).
            CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::ItsManaCost
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::SpendOnlyOnX(_) => {}
            // "Exile The Dominion Bracelet", "Tap Fishing Pole", "Sacrifice Deconstruction
            // Hammer", "Unattach Toralf's Hammer": the permanent that granted the ability, kept as it was activated ([`CostPart::Granter`]).
            CostPart::Granter(action) => pay_with_granter(s, t, sink, action)?,
            // "Unattach an Equipment from Captain America": the attached permanent chosen at
            // announcement, kept on the activation's stack entry ([`CostPart::UnattachFromSource`]).
            CostPart::UnattachFromSource(filter) => {
                unattach_from_source::pay(s, t, sink, filter)?;
            }
            // Only an effect asks for an amount of mana or counters that it works out.
            CostPart::OneOf(_)
            | CostPart::GenericFor(_)
            | CostPart::PayCountersFor(..)
            | CostPart::GetPoison(_) => {
                unreachable!("the card table refuses a cost the engine cannot pay")
            }
        }
        index += 1;
    }
    if mana_paid {
        mill::pay_last(s, t, sink)?;
        random_discard::pay_last(s, t, sink)?;
        finish(s, t, sink, c)
    } else {
        pay_substitutes(s, t, sink, c)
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
            object,
            card,
            face,
            costs,
            ..
        } => {
            let face = t.def(card).face(face);
            if delves(s, t, c.player, object.slot, face) {
                let cards = delve_candidates(s, t, c.player, itself(entry));
                let most = delve_most(s, t, c.player, itself(entry), face, costs, cards)
                    .saturating_sub(squad::graveyard_held(t, entry, &c));
                Some((DELVE_PART, most))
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
        // A part that pays for any mana counts the colored symbols too, as convoke does.
        let counted = match part_at(s, t, entry, part) {
            Some(CostPart::Chosen(_, chosen)) if chosen.measure == Measure::ForMana => {
                convoke::CONVOKE_PART
            }
            _ => part,
        };
        let count = convoke::payable_count(counted, total_by_symbol(s, t, entry, &c, 0)?);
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
    if let Some(n) = opponent::gains(s, t, top(s), &c) {
        return opponent::perform(s, t, sink, c, option, n);
    }
    if removal::paying(s, t, top(s), &c) {
        return removal::perform(s, t, sink, c, option);
    }
    if let Some(beheld) = behold::being_beheld(s, t, top(s), &c) {
        return behold::perform(s, t, sink, c, &beheld, (option, object));
    }
    object_picks::pay_with_object(s, t, sink, c, option, object)
}

/// Asks the player paying for `n` objects, for the cost part numbered `index`.
fn ask_for_objects<L: Layout>(s: &mut State<L>, mut c: Casting<L>, index: u8, n: u8) {
    c.step = CastStep::Objects(PayingObjects::start(index, n));
    s.ask(Pending::Casting(c));
}
