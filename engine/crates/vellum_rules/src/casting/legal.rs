//! Whether a player may begin to cast a spell (CR 601.3), and so which casts a priority
//! decision offers. `activation` does the same for activated abilities (CR 602.5), and
//! `refusal` says why a card the player clicked may not be cast.
//!
//! Implements: CR 305.9

use std::cell::OnceCell;

use crate::bitboard::Bitboard;
use crate::card::{CastTerms, Castings, Face, FaceIx, Keywords, ManaCost, Types};
use crate::continuous::rule_change::{self, prohibits_cast};
use crate::continuous::spell_cost::Raise;
use crate::decision::{Candidates, OPTIONS, Opt, Refusal};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, Small};
use crate::mana::{self, Funds};
use crate::replacement::protection::may_read_mana_values;
use crate::state::{CounterKind, RuleKind, State};
use crate::table::{Capabilities, Capability, GameTable};

use super::costs::{From, base_spell_cost, option_sets, x_range_start};
use super::delve;
use super::mana_payment;
use super::parts;
use super::targets::costs as target_costs;
use super::targets::{Itself, targetable, x as by_x};
use super::timing::needs_flash_target;
use super::{convoke, waterbend};
use cast_condition::{CAST_LIMITS, cast_condition_holds, in_time, zone_allowed};
use vellum_kernel::layout::PaymentCost;

mod activation;
mod card_grants;
mod cast_condition;
mod castable;
mod copies;
mod costed;
pub(super) mod free;
pub(super) mod given_conspire;
mod given_offspring;
pub(super) mod granted;
mod higher_x;
mod kicked;
mod library_top;
mod miracle;
pub use miracle::miracle_payable;
mod opponents;
mod options;
mod others;
mod payment;
mod preparation;
mod reduced_cost;
mod refusal;
mod resources;
pub(super) mod special;
mod spell_costs;
mod spent;
pub(crate) mod split_second;
pub(crate) mod their_hand;
pub(crate) mod their_library;
mod ways;
pub(super) mod why;
mod window;
pub use why::{Action, Failure, why};

pub(crate) use activation::can_forecast;
pub use activation::pointless;
use costed::costed_refusal;
use higher_x::counters_cover;
pub use library_top::life_cost_for_mana;
pub(super) use library_top::{
    begin_under, costs_life, counter_of_cast, face_costs_life, library_as_instant, library_least_x,
    use_library_permission,
};
pub(super) use options::cast_options;
pub use options::payable_responses;
pub(crate) use options::priority_options;
pub(super) use payment::permitted;
pub use payment::phyrexian_least_life;
use payment::{
    higher_x_is_payable, pays_fallback, pays_with_any_type, pays_without_itself,
    pays_without_spending_mana,
};
use refusal::keep_furthest;
pub(crate) use refusal::{lacks_only_mana, refusal};
pub use resources::life_cost_for_amount;
pub(super) use resources::life_for;
pub(crate) use spent::spare_moved;
pub(super) use spent::{granter_spent, spent_by_cost};
use ways::{Ways, cast_sources};
pub use ways::{castable_from_graveyard, only_aftermath_from_graveyard};
pub(super) use ways::{
    hit_granted, only_for_mayhem, use_self_graveyard_permission, uses_self_cast_permission,
};

// Only a spell with one of these keywords can pay with objects, even when another card
// in the same game enables the capability ([`super::payment_keywords`]).
pub(super) const OBJECT_PAYMENT_KEYWORDS: Keywords = Keywords::DELVE
    .union(Keywords::CONVOKE)
    .union(Keywords::IMPROVISE);

/// What every check of one player's options reads, found once for all of them: the mana they
/// could pay with and whether an opponent limits them to sorcery speed, each found at the first
/// check that needs it.
///
/// `TARGETS` is whether a spell or ability needs a legal target to be offered. It is false only
/// for [`payable_responses`]. It is a const parameter rather than a field so that the checks
/// behind every priority decision are compiled separately from the search's copy: with a
/// second caller, the compiler stopped inlining [`activation_options`] into the decision
/// builder that rollouts run, which cost the rollout benchmark about 0.3%.
pub(super) struct Situation<L: Layout = Small, const TARGETS: bool = true> {
    player: Seat,
    /// `Full` once found if more classes of sources than [`Funds`] holds: a stall for whatever
    /// needed them.
    funds: mana::FundsCell<L>,
    sources: mana::DecisionSources<L>,
    restricted: OnceCell<Option<L::Queue<mana::Restricted<L>, { mana::RESTRICTED }>>>,
    spell_costs: OnceCell<rule_change::SpellCosts<L>>,
    probe: rule_change::CastProbe,
    /// The life that the targets being tried add to the spell's cost ([`super::target_life`]):
    /// 0 but within [`refused_on_face`]'s check of them.
    target_life: std::cell::Cell<u8>,
    /// Whether the cast is offered for as much energy as the spell's mana value
    /// ([`super::counters_for_mana`]), which its mana abilities must leave.
    for_energy: bool,
    /// What an effect that serves one spell would let the player spend on the one being checked
    /// ([`super::one_spell`]): none but within [`refused_on_face`]'s check of it.
    once: std::cell::Cell<Option<super::any_mana::Spends>>,
}

impl<L: Layout, const TARGETS: bool> Situation<L, TARGETS> {
    pub(super) fn of(player: Seat) -> Self {
        Situation {
            player,
            funds: OnceCell::new(),
            sources: mana::DecisionSources::new(),
            restricted: OnceCell::new(),
            spell_costs: OnceCell::new(),
            probe: rule_change::CastProbe::new(),
            target_life: std::cell::Cell::new(0),
            for_energy: false,
            once: std::cell::Cell::new(None),
        }
    }

    /// The situation of an offer on `terms` to `player` as an effect resolves.
    pub(super) fn offered(player: Seat, terms: CastTerms) -> Self {
        Situation {
            for_energy: terms.counters_for_mana_value == Some(CounterKind::Energy),
            ..Self::of(player)
        }
    }

    fn funds(&self, s: &State<L>, t: &GameTable) -> Option<&Funds<L>> {
        let funds = self
            .funds
            .get_or_init(|| Funds::of(s, t, self.player))
            .as_ref()
            .ok();
        if funds.is_none() {
            self.probe.mark_incomplete();
        }
        funds
    }

    fn restricted(&self, s: &State<L>, t: &GameTable) -> Option<&[mana::Restricted<L>]> {
        self.restricted
            .get_or_init(|| mana::restricted_sources(s, t, self.player).ok())
            .as_ref()
            .map(Queue::as_slice)
    }

    /// `Full` if a check needed more classes of sources than [`Funds`] holds, so that its answer was
    /// not found: the options listed stand only if this is `Ok`.
    pub(super) fn complete(&self) -> Result<(), Full> {
        if self.probe.incomplete() {
            Err(Full::here())
        } else {
            Ok(())
        }
    }
}

/// Checks whether the proposed face may be cast with these casting options.
#[allow(clippy::too_many_arguments)]
fn refused<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
) -> Option<Refusal<L>> {
    refusal::checked(
        s, t, now, slot, face_index, costs, from, increase, &mut false,
    )
}

/// Why `player` may not cast the card in `slot` with this face and these casting options:
/// the first check it fails, or none if they may. A timing refusal names no permanent here
/// ([`refusal`] does).
///
/// [CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013): "A player can begin to cast
/// a spell only if a rule or effect allows that player to cast it and no rule or effect
/// prohibits that player from casting it."
/// See [CR 716.3a]: "When casting an adventurer card as an Adventure, only the alternative
/// characteristics are evaluated to see if it can be cast."
///
/// [CR 716.3a]: https://yawgatog.com/resources/magic-rules/#R7163a
#[expect(
    clippy::inline_always,
    reason = "with the escape casts a second caller, the compiler called it out of line from \
              the priority decision's casts, which cost the rollout benchmark 0.25%"
)]
#[inline(always)]
#[allow(clippy::too_many_arguments)]
fn refused_on_face<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    face: &'static Face,
    costs: Castings,
    from: From,
    increase: u8,
    timing_checked: bool,
    prohibited: &mut bool,
) -> Option<Refusal<L>> {
    let player = now.player;
    if !t.rules_of(RuleKind::SpendAnyTypeForOneSpell).is_empty() {
        let offered = super::one_spell::offered(s, t, player, face, costs, from.free());
        now.once.set(offered);
    }
    // A rule change that prohibits the cast (CR 601.3 above) is told as a timing refusal.
    let spell = || s.copiable(slot).turned(t, face_index);
    // The permission to cast it for its costs from the top of a library may ask for a larger X.
    // Most faces have no {X}, and pay one test for this.
    let library_x = || {
        // One that asks for a cost beside the spell's others asks for no X.
        if face.cost.x > 0 && costs.added_way().is_none() {
            library_top::asked_x(s, t, player, slot, face, from)
        } else {
            0
        }
    };
    let min_x = || {
        let start = x_range_start(face, costs, t.keyed_grants(), from.free());
        let least = start.unwrap_or(0).max(library_x());
        // Where no X is announced, X is 0, whether or not an effect stops that value.
        u64::from(if start.is_some() {
            let least = rule_change::raised_least_x(s, t, player, face, least);
            super::costs::defined_x::least(s, t, player, slot, face, least)
        } else {
            least
        })
    };
    if !timing_checked && !in_time(s, t, now, slot, face, from) {
        return Some(Refusal::Timing { by: None });
    }
    if prohibits_cast(s, t, player, slot, spell, face, min_x, &now.probe) {
        *prohibited = true;
        return Some(Refusal::Timing { by: None });
    }
    if !zone_allowed(s, player, slot, face) {
        return Some(Refusal::Timing { by: None });
    }
    // Share one capability test for the restrictions on the face. A permission
    // that supplied the timing still has to satisfy the face's condition (CR 601.3).
    let no_mana = if t.can_any(CAST_LIMITS) {
        if !cast_condition_holds(s, t, player, slot, face)
            || !cast_condition::way_allowed(s, t, player, slot, face, costs, from)
        {
            return Some(Refusal::Timing { by: None });
        }
        t.can(Capability::CantSpendMana) && face.cant_spend_mana()
    } else {
        false
    };
    let free = from.free();
    // The checks are pure, so their order changes nothing but their cost: the mana, found
    // once for the decision, first, and the targets, which read the battlefield, last.
    // [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183): "A player can't pay a
    // cost without having the necessary resources to pay it fully."
    let least = x_range_start(face, costs, t.keyed_grants(), free);
    let least = if face.cost.x > 0 {
        match (least, library_x()) {
            // Unannounced, X is 0: too little for a larger ask or an X that can't be 0.
            (None, asked) if asked > 0 || super::costs::spell_least_x(face, costs) > 0 => {
                return Some(Refusal::Timing { by: None });
            }
            (least, asked) => least.map(|least| least.max(asked)),
        }
    } else {
        least
    };
    // An effect may stop single values of X (see CR 601.3).
    let least = least.map(|least| {
        let least = rule_change::raised_least_x(s, t, player, face, least);
        super::costs::defined_x::least(s, t, player, slot, face, least)
    });
    // A permission may ask for a larger X than the spell's own text allows.
    let within_max =
        |x| super::costs::within_x_max(s, t, player, Some(slot), face, costs, x).unwrap_or(true);
    if least.is_some_and(|least| least > 0 && !within_max(least.into())) {
        return Some(Refusal::Timing { by: None });
    }
    if least.is_some_and(|least| !counters_cover(s, t, player, slot, face, costs, least)) {
        return Some(Refusal::Timing { by: None });
    }
    // Whether `cost` can be paid beside `life` life already paid for symbols of the cost.
    let left_refusal = |x, choice, cost: PaymentCost<L>, life: u16| {
        let cost = super::any_mana::left_as_paid(s, t, player, slot, face, cost, now.once.get());
        if no_mana {
            if !pays_without_spending_mana(
                s, t, now, slot, face_index, face, costs, cost, increase, free, x,
            ) {
                return Some(Refusal::Mana);
            }
        } else {
            let Some(funds) = now.funds(s, t) else {
                return Some(Refusal::Mana);
            };
            let pays = payment::pays_plainly(s, t, funds, cost, face, costs)
                || (t.can_any(
                    const {
                        Capabilities::any_of([
                            Capability::MarksMana,
                            Capability::RemembersMana,
                            Capability::PricedMana,
                            Capability::ManaChanges,
                            Capability::PaysWithObjects,
                            Capability::Phyrexian,
                            Capability::AnyTypeMana,
                            Capability::CastsExiled,
                        ])
                    },
                ) && (pays_fallback(
                    s, t, now, funds, cost, player, slot, face_index, face, costs, increase, free,
                    x, life,
                ) || (t.can_either(Capability::AnyTypeMana, Capability::CastsExiled)
                    && pays_with_any_type(
                        s, t, now, funds, cost, slot, face_index, face, costs, increase, from, x,
                        life,
                    ))));
            if !pays
                || (t.can(Capability::HandMana)
                    && !pays_without_itself(
                        s,
                        t,
                        funds,
                        cost,
                        slot,
                        mana::Paying::casting(s, t, slot, face_index)
                            .cast_by(s, t, player)
                            .for_costs(t, face, costs, free),
                    ))
            {
                return Some(Refusal::Mana);
            }
        }
        // CR 601.2h: the player pays the total cost, including any parts funded by earlier parts.
        if from.pays_life()
            && !super::life_for_mana::payable_for_life(s, t, player, slot, face, costs)
        {
            return Some(Refusal::Cost);
        }
        let payable = if t.can_either(Capability::UsesPermanentToCast, Capability::CardOutlet)
            || mana_payment::takes_from_hand(s, t, slot, face, costs)
        {
            mana_payment::whole_cost_payable(
                s,
                t,
                player,
                slot,
                face_index,
                face,
                costs,
                from,
                cost,
                Bitboard::EMPTY,
                choice,
                life,
                now.target_life.get(),
                0,
                now.once.get(),
            )
        } else {
            parts::spell_payable(s, t, player, slot, face, costs)
        };
        match payable {
            Ok(true) => {}
            Ok(false) => return Some(Refusal::Cost),
            Err(_) => {
                now.probe.mark_incomplete();
                return Some(Refusal::Cost);
            }
        }
        now.lacks_target_life(s, t, slot, face, costs, life)
            .then_some(Refusal::Cost)
    };
    // `less` generic mana is taken off together with what the rules change of the cost.
    let choice_refusal = |x, base: &ManaCost<u64>, less: u64, choice| {
        let base = *base;
        let cost = if less == 0 {
            now.apply_spell_cost(s, t, slot, face, costs, x, base)
        } else {
            let less = rule_change::Less::generic(less);
            now.reduce_spell_cost(s, t, slot, face, costs, x, base, less)
        };
        let Ok(cost) = cost.and_then(super::costs::fit_cost::<L>) else {
            now.probe.mark_incomplete();
            return Some(Refusal::Mana);
        };
        let refusal = left_refusal(x, choice, cost, 0);
        if t.can(Capability::Assist) && matches!(refusal, Some(Refusal::Mana)) {
            let way = (slot, face_index, face, costs);
            let rest = super::assist::helped(s, t, player, way, from, cost, &now.probe);
            if rest.is_some_and(|rest| left_refusal(x, choice, rest, 0).is_none()) {
                return None;
            }
        }
        if refusal.is_some()
            && super::color_for_life::possible(t)
            && payment::pays_with_life(s, t, now, slot, face, costs, x, base, &|cost, life| {
                left_refusal(x, choice, cost, life).is_none()
            })
        {
            return None;
        }
        refusal
    };
    let lowered_refusal = |x, base: ManaCost<u64>, less| {
        // Nearly every spell has one cost, and reaching its check through the callback below cost
        // the rollout benchmark 0.14%.
        if !super::cost_choice::may_choose(t, face) {
            return choice_refusal(x, &base, less, None);
        }
        let life = now.target_life.get();
        let check = |base: ManaCost<u64>, choice| choice_refusal(x, &base, less, choice);
        super::cost_choice::spell_refusal(s, t, player, slot, (face, costs), base, x, life, &check)
    };
    let base = |x| base_spell_cost(s, t, player, slot, face, costs, x, increase.into(), free);
    let raised_base_refusal = |x, base, raise: Raise| {
        // A choice of costs must leave enough life for the targets.
        now.target_life.set(raise.life);
        let base = target_costs::raised(base, raise.mana.max(0));
        let refusal = lowered_refusal(x, base, raise.mana.min(0).unsigned_abs());
        now.target_life.set(0);
        refusal
    };
    let raised_refusal = |x, raise| raised_base_refusal(x, base(x), raise);
    let itself = || {
        let timed = matches!(from, From::Priority | From::PriorityFree);
        Itself::casting(slot, face_index, costs)
            .costing_more(increase)
            .for_flash(timed && needs_flash_target(s, t, player, slot, face, 0))
    };
    // An emerge, harmonize or offering cost is paid with some permanent's reduction (see CR
    // 702.119a, see CR 702.180a and see CR 702.48a).
    // So is a spell whose caster may give up any number of objects for a lower cost.
    // Any-number and counter reductions are printed casting options. Granted emerge
    // and harmonize can apply to a face without options, but are recorded in `costs`.
    if t.can(Capability::UsesPermanentToCast)
        && (!costs.is_empty() || !face.casting.is_empty())
        && let Some(reduces) = reduced_cost::Reduction::of(s, t, player, slot, face, costs)
    {
        if !matches!(reduces, reduced_cost::Reduction::Both(_))
            && super::reduced::reduces_twice(face, costs, t.keyed_grants())
        {
            return Some(Refusal::Cost);
        }
        let at = (slot, face_index, face, costs, itself());
        return reduced_cost::refused(s, t, now, at, &base, increase, from, least, reduces);
    }
    let after = now.for_targets(s, t, slot, face, costs);
    let view = after.as_deref().unwrap_or(s);
    if t.can(Capability::CostedModes)
        && let Some(modal) = face
            .spell_ability_with(costs)
            .and_then(vellum_card::Ability::modes)
        && modal.has_mode_costs()
    {
        return costed_refusal(
            view,
            t,
            now,
            Itself::casting(slot, face_index, costs).costing_more(increase),
            modal,
            |picks| {
                let with_modes = super::costs::add_mode_costs(base(0), modal, picks);
                let unpriced = lowered_refusal(0, with_modes, 0);
                if !(TARGETS && target_costs::priced(t))
                    || unpriced.is_some() && !target_costs::may_lower(t)
                {
                    return unpriced;
                }
                let pays = |raise| raised_base_refusal(0, with_modes, raise).is_none();
                payment::modes_refused(
                    view, t, now, slot, face_index, face, costs, increase, picks, pays,
                )
                .map(|refusal| unpriced.unwrap_or(refusal))
            },
        );
    }
    if TARGETS
        && let Some(least) = least
        && t.can(Capability::XTargets)
        && let cast = (slot, face_index, face, costs, increase)
        && let Some(refusal) = by_x::refusal(view, t, player, cast, least, &now.probe, &mut {
            raised_refusal
        })
    {
        return refusal;
    }
    // A spell that costs less for some targets may be payable with those alone, which the check
    // of its targets below finds.
    let may_fall = TARGETS
        && target_costs::priced(t)
        && target_costs::may_fall(t, face.spell_ability_with(costs));
    let unpriced_refusal = || {
        let x = u64::from(least.unwrap_or(0));
        let refusal = lowered_refusal(x, base(x), 0)?;
        let higher = least.is_some_and(|least| {
            higher_x_is_payable(s, t, now, (slot, face), least, |x| {
                within_max(x) && lowered_refusal(x, base(x), 0).is_none()
            })
        });
        if higher {
            return None;
        }
        // Some mana may pay only for the spell kicked, which may cost less.
        if t.can(Capability::Replicate)
            && t.can_either(Capability::RemembersMana, Capability::PricesKicked)
        {
            kicked::refusal(
                s, t, now, slot, face_index, face, costs, from, increase, refusal,
            )
        } else {
            Some(refusal)
        }
    };
    if !may_fall && let Some(refusal) = unpriced_refusal() {
        return Some(refusal);
    }
    if !TARGETS {
        return None;
    }
    let ability = face.spell_ability_with(costs);
    let itself = itself().announcing(least.unwrap_or(0).into());
    // Few games have protection that reads a mana value. Preparing the call for each spell with no
    // legal target cost the rollout benchmark 0.17%.
    let higher = || {
        if least.is_none() || !may_read_mana_values(view, t) {
            return Some(Refusal::Target);
        }
        let way = (slot, face, costs, from);
        higher_x::refusal(view, t, player, way, itself, least, &now.probe, &mut {
            raised_refusal
        })
    };
    if !targetable(view, t, ability, player, itself, 0, None)
        || (!costs.is_empty()
            && t.can(Capability::ModalSpells)
            && super::modal::entwine_refused(view, t, face, costs, player, itself))
    {
        return higher();
    }
    if !target_costs::priced(t) {
        return None;
    }
    let payable_at = |x| {
        target_costs::some_payable(view, t, ability, face, player, itself, x, &mut |raise| {
            // The cost without a target was checked above, where no target lowers it.
            Ok(!may_fall && raise == Raise::NONE || raised_refusal(x, raise).is_none())
        })
        .unwrap_or(true)
    };
    if payable_at(u64::from(least.unwrap_or(0)))
        || may_fall
            && least.is_some_and(|least| {
                higher_x_is_payable(s, t, now, (slot, face), least, |x| {
                    within_max(x) && payable_at(x)
                })
            })
    {
        return None;
    }
    higher()?;
    // Where no target lowers the cost enough, the reason is what the spell costs without them.
    let unpriced = if may_fall { unpriced_refusal() } else { None };
    Some(unpriced.unwrap_or(Refusal::Target))
}
