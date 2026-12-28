//! Whether a player may begin to activate an ability (CR 602.5), and so which activations a
//! priority decision offers.
//!
//! Implements: CR 606.3, CR 606.6

use crate::bitboard::Bitboard;
use crate::card::{
    Ability, AbilityKind, CostAction, FaceAbility, Limit, ObjectAbility, TargetSpec, Timing, Types,
};
use crate::continuous::{ability_cost, rule_change};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::game::plot_top;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::mana;
use crate::objects::designation;
use crate::state::{CounterKind, State, Tracker, Zone, ZoneKey};
use crate::table::{Capabilities, Capability, GameTable};

use super::super::activation_payment::{self, ActivationPayment};
use super::super::convoke;
use super::super::owed;
use super::super::own_mana_cost;
use super::super::parts;
use super::super::targets::{Itself, targetable_through};
use super::super::timing::{activated, sorcery_timing};
use super::super::x_from_cost;
use super::opponents;
use super::others::{ActivationRows, activation_rows, granted, has_others, has_others_derived};
use super::resources::{ability_payable, least_paid_x, player_resources_payable};
use super::{Failure, Situation, card_grants, split_second};
use super::{spare_moved, spent_by_cost};
use crate::card::{ManaCost, Measure};

mod exact_total;
mod paid_card;
mod phyrexian;
pub(super) use phyrexian::activation_life as phyrexian_activation_life;
mod some_x;
use some_x::{least_counters_there, least_x_payable, some_x_has_targets};
mod untapped;
use untapped::{can_untap, granter_payable, spent_with_granter};

/// Checks one source against the same prohibitions as the priority scan.
pub(super) fn prohibited<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    let rules = rule_change::prohibitions(s, t, player);
    !rules.is_empty()
        && rule_change::unprohibited(s, t, rules, player, Bitboard::single(slot)).is_empty()
}

/// A level bar can only be activated from the preceding level (see CR 717.2a).
#[cold]
fn at_previous_level<L: Layout>(s: &State<L>, slot: L::Slot, a: &Ability) -> bool {
    if let vellum_card::Designation::LevelUp(level) = a.designation() {
        s.class_level(slot) == level - 1
    } else {
        true
    }
}

/// Whether `player` may activate `ability` now, after selecting sources they can activate.
///
/// [CR 602.5](https://yawgatog.com/resources/magic-rules/#R6025): "A player can't begin to
/// activate an ability that's prohibited from being activated."
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
pub(super) fn activatable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    let Some((source, index)) = activated(s, t, slot, ability) else {
        return false;
    };
    let a = source.face(t).ability(index);
    a.kind() == AbilityKind::Activated
        && activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
}

pub(super) fn tap_failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> Option<Failure> {
    let o = s.object(slot);
    // CR 118.3: "a permanent that's already tapped can't be tapped to pay a cost". CR
    // 602.5a: "A creature's activated ability with the tap symbol ... in its activation
    // cost can't be activated unless the creature has been under its controller's control
    // since the start of their most recent turn."
    if o.is_tapped() {
        return Some(Failure::Tapped);
    }
    if rule_change::too_new_to_tap(s, t, slot, s.derived(slot)) {
        return Some(Failure::SummoningSickness);
    }
    None
}

/// "Reveal the creature type you chose": whether the cost asks for that of a player who has made
/// no secret choice for the permanent in `slot`.
#[cold]
#[inline(never)]
fn nothing_to_reveal<L: Layout>(s: &State<L>, player: Seat, slot: L::Slot, a: &Ability) -> bool {
    a.cost().does(CostAction::RevealChoice) && s.secret_choice(player, slot).is_none()
}

/// Whether the object in `slot` has the counters that its loyalty ability `a` takes from it as
/// `player` activates it. CR 606.6: "A loyalty ability with a negative loyalty cost, taking
/// into account any additional costs, can't be activated unless the permanent has at least that
/// many loyalty counters on it." "−X" can be activated with an X of 0, and the X offered stops at
/// the counters there. A cost that puts counters on a permanent that can't have them can't be paid
/// (see CR 118.3).
#[inline]
fn loyalty_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> bool {
    // An addition to loyalty costs is part of the total (see CR 606.5).
    let printed = a.cost().loyalty_change();
    let change = i64::from(printed.unwrap_or(0))
        .saturating_add(ability_cost::loyalty_added(s, t, player, slot));
    let counters = vellum_kernel::Number::to_i64(s.object(slot).counters().loyalty);
    // An X may take off all that is added ([`super::super::x_options`]).
    let puts = change > 0 && printed.is_some();
    counters.saturating_add(change) >= 0
        && !(puts && rule_change::permanent_cant_get_counters(s, t, slot, CounterKind::Loyalty))
}

/// Why `player` may not activate the loyalty ability `a` of the permanent in `slot` now, if its
/// counters, a ban, the time or an activation earlier in the turn stops them.
#[inline]
fn loyalty_failure<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    a: &Ability,
) -> Option<Failure> {
    // CR 606.3: "A player may activate a loyalty ability of a permanent they control any
    // time they have priority and the stack is empty during a main phase of their turn,
    // but only if no player has previously activated a loyalty ability of that permanent
    // that turn." The timing first, so that most decisions read no tracker. A rule
    // change may put "any time they could cast an instant" where the rule has the main
    // phase.
    if rule_change::loyalty_prohibited(s, t, player, slot) {
        return Some(Failure::RuleChange);
    }
    if !loyalty_payable(s, t, player, slot, a) {
        return Some(Failure::Cost);
    }
    if !sorcery_timing(s, player) && !rule_change::loyalty_as_instant(s, t, slot) {
        return Some(Failure::Timing);
    }
    if s.tracked(Tracker::LoyaltyActivated, slot) && !rule_change::loyalty_again(s, t, slot, player)
    {
        return Some(Failure::Limit);
    }
    None
}

pub(super) fn activation_failure<L: Layout, const TARGETS: bool, const CHECK_LIMIT: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Option<Failure> {
    let player = now.player;
    let o = s.object(slot);
    // See CR 113.6b: "An ability that states which zones it functions in functions only from
    // those zones."
    // An effect may let a plot ability function on top of a library (see CR 702.170f). "Abilities
    // of emblems function in the command zone." (see CR 114.4).
    let functions = a.zones().contains(o.zone())
        || s.is_emblem(slot)
        || t.can(Capability::LibraryTop) && plot_top::allows(s, t, player, slot, a);
    if !functions {
        return Some(Failure::Zone);
    }
    // A max speed ability of a card in another zone, which no layer withholds (see CR 702.178b).
    if t.can(Capability::DesignatedAbilities) && !designation::available(s, t, slot, a) {
        return Some(Failure::Limit);
    }
    if CHECK_LIMIT && let Some(reason) = restricted(s, t, player, slot, ability, a) {
        return Some(reason);
    }
    // {0} may be paid rather than the whole cost (see CR 118.9).
    let pays_nothing = rule_change::pays_nothing(s, t, player, slot, a);
    if a.cost().does(CostAction::Tap)
        && let Some(reason) = tap_failure(s, t, slot)
    {
        return Some(reason);
    }
    if (a.cost().untaps() && !can_untap(s, t, slot))
        || (a.cost().does(CostAction::Unattach) && s.object(slot).attachment().is_none())
        || (a.cost().does(CostAction::Sacrifice)
            && rule_change::cant_sacrifice_to_pay(s, t, player, slot))
        || (t.can(Capability::SecretChoices) && nothing_to_reveal(s, player, slot, a))
        || rule_change::costs_a_barred_counter(s, t, slot, a)
        || (a.least_x() > 0 && !pays_nothing && !least_counters_there(s, t, player, slot, a))
    {
        return Some(Failure::Cost);
    }
    // CR 118.3: "A player can't pay a cost without having the necessary resources to pay it
    // fully."
    if a.cost().chooses() && !pays_nothing {
        let words = s.ability_words(t, slot, ability);
        if a.takes_x_from_cost() {
            let aimed = TARGETS && a.modes().is_none();
            if let Some(reason) = x_from_cost::failure(s, t, player, slot, a, words, aimed) {
                return Some(reason);
            }
        } else if !ability_payable(s, t, player, slot, a, words)
            || (a.least_x() > 0 && !least_x_payable(s, t, player, slot, a, words))
        {
            return Some(Failure::Cost);
        }
    }
    if a.cost().pays_player_resources_or_chooses()
        && !pays_nothing
        && !(player_resources_payable(s, t, player, a.cost().parts(), a.least_x())
            && granter_payable(s, t, player, slot, ability, a))
    {
        return Some(Failure::Cost);
    }
    let Some(x) = least_paid_x(s, t, now, slot, a, pays_nothing) else {
        return Some(Failure::Cost);
    };
    if lacks_counters(s, slot, a) {
        return Some(Failure::Cost);
    }
    let timely = if a.is_loyalty() {
        if let Some(reason) = loyalty_failure(s, t, player, slot, a) {
            return Some(reason);
        }
        true
    } else {
        // CR 602.5d: "Activated abilities that read 'Activate only as a sorcery' mean the
        // player must follow the timing rules for casting a sorcery spell".
        match a.timing() {
            Timing::Sorcery => {
                (sorcery_timing(s, player) || rule_change::equips_as_instant(s, t, player, a))
                    && (!t.can(Capability::DesignatedAbilities) || at_previous_level(s, slot, a))
            }
            // CR 602.5: "A player can't begin to activate an ability that's prohibited
            // from being activated." The restriction follows the player taking the turn.
            Timing::YourTurn => {
                s.turn().active() == player || rule_change::on_any_turn(s, t, player, a)
            }
            // Forecast's (see CR 702.57b): "A forecast ability may be activated only during
            // the upkeep step of the card's owner".
            Timing::YourUpkeep => {
                s.turn().active() == player
                    && s.turn().step() == vellum_kernel::state::TurnStep::Upkeep
            }
            Timing::Instant | Timing::AsInstant => true,
            // A special action that may be taken only when its card could be cast (see
            // CR 116.2f): suspend's.
            Timing::AsCastable => super::castable::could_begin_to_cast(s, t, player, slot),
        }
    };
    if !timely {
        return Some(Failure::Timing);
    }
    if a.cost().chooses() && a.cost().measure() == Some(Measure::TotalManaValueX) {
        return exact_total::failure::<L, TARGETS>(s, t, now, slot, ability, a);
    }
    // Check the mana before finding targets.
    if !activation_payable(s, t, now, slot, ability, a, x) {
        return Some(Failure::Mana);
    }
    (TARGETS
        && if let Some(modal) = a.modes() {
            !super::costed::modes_targetable(s, t, modal, player, s.object_ref(slot), ability)
        } else {
            // The targets of an X that the cost settles were found with that cost.
            !a.takes_x_from_cost() && !has_targets(s, t, now, slot, ability, a)
        })
    .then_some(Failure::Target)
}

/// Whether the cost of `a` removes more counters from the permanent in `slot` than are on it, of
/// their kind or, for counters of any kind, in all (see CR 118.3): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
#[inline]
fn lacks_counters<L: Layout>(s: &State<L>, slot: L::Slot, a: &Ability) -> bool {
    (a.cost().removes())
        .is_some_and(|(kind, n)| crate::zones::counters::any::on(s, slot, kind) < u64::from(n))
}

/// Whether each target of `a`, an ability of the object in `slot`, has something legal to choose.
/// A target X counts or compares with, as "with mana value X", may have it for some X and not
/// for 0.
#[inline]
fn has_targets<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    if t.can(Capability::XTargets)
        && a.cost().announces_x()
        && a.targets().iter().any(TargetSpec::filled_by_x)
    {
        return some_x_has_targets(s, t, now, slot, ability, a);
    }
    targetable_through(
        s,
        t,
        Some(a),
        now.player,
        Itself::default(),
        0,
        Some(s.object_ref(slot)),
        || s.ability_words(t, slot, ability),
    )
}

/// Why the ability's own instructions stop `player` from activating it now, if they do: it is for
/// the opponents of its object's controller, or its limit or condition refuses it.
#[inline]
fn restricted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Option<Failure> {
    if t.can(Capability::OpponentsActivate) && opponents::refuses(s, player, slot, a) {
        return Some(Failure::Controller);
    }
    // CR 602.5: "A player can't begin to activate an ability that's prohibited from being
    // activated." A ban on every ability, or on all but mana and loyalty abilities, is asked of
    // each ability. To suspend, foretell or plot a card is a special action, not an ability (see
    // CR 116.2).
    if a.kind() == AbilityKind::Activated
        && !a.is_special_action()
        && rule_change::bans_ability(s, t, player, a)
    {
        return Some(Failure::RuleChange);
    }
    // CR 602.5b: "the restriction continues to apply to that object even if its
    // controller changes."
    ((a.limit() != Limit::None
        || a.condition().is_some()
        || matches!(ability, ObjectAbility::Lent(..)))
        && t.can(Capability::AbilityUsedThisTurn)
        && !limit_allows(s, t, player, slot, ability, a))
    .then_some(Failure::Limit)
}

/// Whether the ability's activation limit ([`Limit`]) and its "Activate only if" condition let
/// it be activated now. Out of line: only a game with such an ability asks.
#[cold]
#[inline(never)]
fn limit_allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> bool {
    // The use is kept by the ability's kind as well as its index, so a granted, merged or lent
    // ability at the index of an own ability has a limit of its own.
    let allowed = match s.activation_limit(t, ability, a) {
        // Only a triggered ability says "for the first time each turn" and the one after it.
        Limit::None | Limit::FirstTimeEachTurn | Limit::DoOnceEachTurn => true,
        Limit::OnceEachTurn => !s.used_this_turn(t, slot, ability),
        limit @ (Limit::TwiceEachTurn | Limit::ThriceEachTurn) => {
            s.uses_left_this_turn(t, slot, limit, ability) != Some(0)
        }
        // See CR 702.142a: "Activate only if this creature attacked this turn and only once
        // each turn." Only a creature declared as an attacker attacked (see CR 508.4), which
        // the tracker notes. Or an effect lets the creature boast twice this turn.
        Limit::Boast => {
            s.tracked(Tracker::AttackedThisTurn, slot)
                && (!s.used_this_turn(t, slot, ability)
                    || rule_change::boasts_again(s, t, slot, ability))
        }
        // See CR 702.177a: "Activate only once." See CR 702.193a: "Activate this ability only
        // once." The memo ends with the object, so a permanent that returns is a new object
        // that may activate it again (see CR 400.7).
        // "Activate only once." (see CR 602.5b) is kept the same way.
        Limit::PowerUp | Limit::Once => !s.used_once(t, slot, ability),
        // Or an effect lets the player activate it as though it hadn't been (see CR 702.177b).
        Limit::Exhaust => {
            !s.used_once(t, slot, ability) || rule_change::exhausts_again(s, t, player)
        }
    };
    // See CR 602.5: "A player can't begin to activate an ability that's prohibited from being
    // activated", as one whose "Activate only if" condition is false is.
    allowed
        && a.condition().is_none_or(|condition| {
            crate::interpret::holds_for_activator(
                s,
                t,
                slot,
                player,
                condition,
                s.ability_words(t, slot, ability),
            )
        })
}

/// Whether the player can pay the mana cost of `a` with `x` as its X, some of its symbols with life
/// where they may.
#[inline]
fn activation_payable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u64,
) -> bool {
    if t.can(Capability::GivesCardAbilities) && a.cost().is_paid_card_mana_cost() {
        return paid_card::payable(s, t, now, slot, ability, a);
    }
    mana_or_life_payable(s, t, now, slot, ability, a, x)
}

/// [`activation_payable`] of a cost whose mana is known.
#[inline]
fn mana_or_life_payable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u64,
) -> bool {
    activation_mana_payable(s, t, now, slot, ability, a, x)
        || (t.can(Capability::Phyrexian)
            && phyrexian::least_symbols(s, t, now, slot, ability, a, x).is_some())
}

/// Whether the activation can fund its mana with `x` as its X, and any part paid in place of
/// generic mana.
#[inline]
pub(super) fn activation_mana_payable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u64,
) -> bool {
    if own_mana_cost::unpayable(s, t, slot, a) {
        return false;
    }
    let Ok(cost) = super::super::costs::activation_mana_at(s, t, now.player, slot, a, x, 0) else {
        return false;
    };
    activation_pays(s, t, now, slot, ability, a, cost, x, 0)
}

/// Whether the player can pay `cost`, what is left of the mana cost of `a` with `x` as its X once
/// `paid_life` life is paid for symbols of it.
#[inline]
#[allow(clippy::too_many_arguments)]
fn activation_pays<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    cost: ManaCost,
    x: u64,
    paid_life: u16,
) -> bool {
    let player = now.player;
    // The activation's nonmana costs have already been checked. A zero mana cost needs
    // no source scan, even if some of its other costs consume potential mana sources.
    if cost.is_zero() {
        // With no mana abilities to activate, the permanents the cost untaps are tapped by now.
        return a.cost().chosen_untap().is_none_or(|chosen| {
            let words = s.ability_words(t, slot, ability);
            let source = parts::SourceStatus::of(a.cost());
            parts::untap_payable(s, t, player, slot, chosen, words, source)
        });
    }
    // What raises a cost that {0} replaced is generic mana, and nothing else is paid.
    if x == 0 && rule_change::pays_nothing(s, t, player, slot, a) {
        let keyworded = mana::Keyworded::asked_of(t, a);
        let paying = mana::Paying::activating(s, t, slot, keyworded).beginning(s, t, slot);
        return (now.funds(s, t))
            .is_some_and(|funds| funds.pays_for(s, t, cost, Bitboard::EMPTY, paying));
    }
    let color_rule = activation_payment::has_rule(t) && activation_payment::has_symbols(cost);
    let checks_remaining_costs = color_rule
        || (activation_payment::needs_planner(t) && activation_payment::takes_objects(t, a.cost()));
    let spent = spent_with_granter(s, t, slot, ability, a);
    let owes = owed::of_cost(t, a.cost(), x).and_life(paid_life);
    let granted = (t.can(Capability::ReadsGranter) && a.cost().takes_granter())
        .then(|| super::super::steps::granter(s, t, slot, ability, a))
        .flatten();
    // Only mana that a card remembers asks whether it pays for an equip ability or a Class level.
    let keyworded = mana::Keyworded::asked_of(t, a);
    let paying = mana::Paying::activating(s, t, slot, keyworded)
        .owing_all(owes)
        .activating_ability(a)
        .beginning(s, t, slot)
        .snowy(t, a);
    let paying = spare_moved(paying, t, slot, a, granted.map(|g| g.slot));
    let substitute = if a.cost().chooses() {
        parts::substitute(a.cost().parts(), x)
    } else {
        None
    };
    let tapped = (a.cost().chooses())
        .then(|| some_x::taps_chosen(s, t, player, slot, ability, a, x))
        .flatten();
    now.funds(s, t).is_some_and(|funds| {
        let pays = |spent: Bitboard<L::Slot>| {
            let payment = checks_remaining_costs.then(|| {
                ActivationPayment::new(
                    s.object_ref(slot),
                    player,
                    spent,
                    a,
                    s.ability_words(t, slot, ability),
                )
                .owing(paying)
                .with_x(x)
                .with_lent_any_color(s.lent_any_color(t, ability))
            });
            if let Some((_, action, chosen, most)) = substitute {
                let words = s.ability_words(t, slot, ability);
                let objects = parts::candidates_through(s, t, player, slot, action, chosen, words);
                let cost = cost
                    .map_generic(L::Mana::from)
                    .try_map_symbols()
                    .expect("printed symbols fit");
                let Some(payment) = payment else {
                    if chosen.measure == Measure::ForMana {
                        return convoke::creatures_pay(s, t, funds, cost, objects, spent, paying);
                    }
                    return parts::payable_with_substitutes(
                        s, t, funds, cost, most, objects, spent, paying,
                    );
                };
                parts::after_free_substitutes(s, t, funds, cost, most, objects, spent, paying)
                    .map_or_else(
                        |_| mana::assumed_payable(),
                        |cost| payment.payable_with_funds(s, t, funds, cost),
                    )
            } else if let Some(payment) = payment {
                payment.payable_with_funds(
                    s,
                    t,
                    funds,
                    cost.map_generic(L::Mana::from)
                        .try_map_symbols()
                        .expect("printed symbols fit"),
                )
            } else {
                funds.pays_for(s, t, cost, spent, paying)
            }
        };
        // A permanent the cost taps cannot also have tapped for its mana.
        match tapped {
            Some(taps) => taps.beside_mana(s, t, spent, &pays),
            None => pays(spent),
        }
    })
}

/// Whether activating `ability` of the object in `slot` now would do nothing, as its effect
/// says ([`Ability::needs`]): its cost would be paid and its effect find nothing to act on.
/// The activation is still legal (CR 602.2);
/// [`Profile::hides_pointless`](crate::profile::Profile) says who isn't offered it.
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
pub fn pointless<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    let Some((source, index)) = activated(s, t, slot, ability) else {
        return false;
    };
    has_no_effect(s, t, slot, ability, source.face(t).ability(index))
}

pub(super) fn has_no_effect<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    id: ObjectAbility,
    ability: &Ability,
) -> bool {
    ability.needs().is_some_and(|objects| {
        crate::interpret::names_nothing(s, t, slot, objects, s.ability_words(t, slot, id))
    })
}

/// Appends the abilities `player` can activate now. see CR 117.1b: "A player may activate an
/// activated ability any time they have priority."
#[expect(
    clippy::inline_always,
    reason = "keeps the common activation scan in the priority decision's hot path"
)]
#[inline(always)]
pub(super) fn activation_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    // Split second shares this test, which already reads the capabilities' second word, so
    // the common path costs no more for it.
    if t.can_any(
        const {
            Capabilities::any_of([
                Capability::Grants,
                Capability::Merges,
                Capability::AbilityUsedThisTurn,
                Capability::StackStatics,
                Capability::OpponentsActivate,
            ])
        },
    ) {
        return special_activation_options(s, t, now, out);
    }
    activation_options_for::<L, TARGETS, false>(s, t, now, out)
}

/// Only games with acquired abilities, per-ability limits, abilities that opponents activate or
/// split second need the extended scan. While a spell with split second is on the stack, it takes back the casts the options
/// hold and adds no activation ([`split_second`]); mana abilities and special actions are
/// added to the decision after these.
#[cold]
#[inline(never)]
fn special_activation_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if split_second::locks(s, t) {
        out.retain(|o| !matches!(o, Opt::Cast { .. }));
        return Ok(());
    }
    activation_options_for::<L, TARGETS, true>(s, t, now, out)?;
    if t.can(Capability::OpponentsActivate) {
        opponents::options(s, t, now, out)?;
    }
    Ok(())
}

#[allow(
    clippy::disallowed_methods,
    reason = "reads each own activated ability by its index from `FaceFacts::activated`"
)]
#[expect(
    clippy::inline_always,
    reason = "keeps the common activation scan in the priority decision's hot path"
)]
#[inline(always)]
fn activation_options_for<L: Layout, const TARGETS: bool, const CHECK_EXTRAS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    // Activations that would do nothing, left out for the player the profile hides them from,
    // where a card of the game has one.
    let prunes = TARGETS && s.profile().hides_pointless.contains(player) && t.needy();
    // Most objects have no activated ability; leaving them out before collapsing saves
    // comparing them. Whether one has is part of what collapsing compares (its card, face
    // and granted abilities), so the result is the same.
    let facts = |slot: L::Slot| s.definition(slot).facts(t);
    // Abilities that are not those of the face up: granted ones, and those of the cards under
    // a merged permanent, in a game with a card that grants one or merges.
    let others = CHECK_EXTRAS && t.can_either(Capability::Grants, Capability::Merges);
    let rows = if others {
        activation_rows(s, t)
    } else {
        ActivationRows::default()
    };
    let extra = |slot| others && has_others(s, t, slot, rows);
    // Only a permanent has abilities other objects granted it or cards under it, so the scan
    // of the battlefield reads them from the layer results it has in hand, and no object in
    // another zone has them.
    let activates = |slot, d: &crate::state::Derived<L>| {
        facts(slot).activates() || (others && has_others_derived(s, t, slot, d.granted, rows))
    };
    // CR 602.5: "A player can't begin to activate an ability that's prohibited from being
    // activated." Simple type locks use the same layer results as the controller check.
    let prohibited = rule_change::prohibitions(s, t, player);
    let types = if prohibited.is_empty() {
        Some(Types::NONE)
    } else if !CHECK_EXTRAS && rule_change::asks_each_ability(t, prohibited) {
        // Only the extended scan asks each ability about the ban ([`restricted`]).
        return special_activation_options(s, t, now, out);
    } else {
        rule_change::simple_lock_types(t, prohibited)
    };
    let permanents = match types {
        Some(Types::NONE) | None => activators_on_battlefield(s, player, activates),
        Some(types) => activators_on_battlefield(s, player, |slot, d| {
            !d.types.intersects(types) && activates(slot, d)
        }),
    };
    let mut other_zones = s.zone(ZoneKey::Of(player, Zone::Hand));
    if t.can_either(
        Capability::ActivatesFromGraveyardOrExile,
        Capability::LibraryTop,
    ) {
        other_zones |= seldom_used_zones(s, t, player);
        if t.can(Capability::GivesCardAbilities) {
            card_grants::options(s, t, now, prunes, out)?;
        }
    }
    let objects = permanents | other_zones.filter(|slot| facts(slot).activates());
    let objects = if types.is_none() {
        rule_change::unprohibited(s, t, prohibited, player, objects)
    } else {
        objects
    };
    Candidates::<L>::extend_options(out, collapse(s, objects), |out, slot| {
        // Of its own abilities, only the activated ones can be activated (see CR 602.1), so the
        // rest are not checked; granted ones and those of the cards under a merged permanent
        // are checked out of line only when present. One it has lost
        // can't be activated (see CR 613.1f): asked once of a permanent that has them all, as
        // most have.
        let def = s.definition(slot);
        let face = def.face(t);
        let lost = !s.has_every_ability(slot);
        for i in def.facts(t).activated() {
            let ability = ObjectAbility::Own(i);
            let a = face.ability(FaceAbility::Own(i));
            debug_assert_eq!(a.kind(), AbilityKind::Activated);
            if (!lost || s.has(t, slot, ability))
                && activation_failure::<L, TARGETS, CHECK_EXTRAS>(s, t, now, slot, ability, a)
                    .is_none()
                && !(prunes && has_no_effect(s, t, slot, ability, a))
            {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        if extra(slot) {
            extra_activation_options(s, t, now, slot, rows, prunes, out)?;
        }
        Ok(())
    })
}

/// CR 602.2: "Only an object's controller (or its owner, if it doesn't have a controller)
/// can activate its activated ability unless the object specifically says otherwise."
/// Read each permanent's controller alongside its derived characteristics.
#[inline]
fn activators_on_battlefield<L: Layout>(
    s: &State<L>,
    player: Seat,
    activates: impl Fn(L::Slot, &crate::state::Derived<L>) -> bool,
) -> Bitboard<L::Slot> {
    s.permanents_with_derived()
        .filter(|&(slot, d)| d.controller == player && activates(slot, d))
        .map(|(slot, _)| slot)
        .collect()
}

/// Out of line: appends granted and merged activated abilities of `slot`, only in games with
/// `Capability::Grants` or `Capability::Merges`.
#[allow(
    clippy::disallowed_methods,
    reason = "reads an activated ability by its place on the face `activated` names"
)]
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn extra_activation_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    rows: ActivationRows,
    prunes: bool,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let lost = !s.has_every_ability(slot);
    let def = s.definition(slot);
    let face = def.face(t);
    for (ability, printed) in granted(s, t, slot, true, rows) {
        // A copy of a Thespian's Stage that is given "this ability" has two instances of it
        // (see [CR 113.2c]): "If an object has multiple instances of the same ability, each
        // instance functions independently." Activating one is activating the same ability
        // as the other, so a grant of what the face already says is not offered again.
        //
        // [CR 113.2c]: https://yawgatog.com/resources/magic-rules/#R1132c
        if printed.is_some_and(|granted| {
            def.facts(t)
                .activated()
                .any(|i| face.ability(FaceAbility::Own(i)).repeats(granted))
        }) {
            continue;
        }
        let legal = if let Some(a) = printed {
            activation_failure::<L, TARGETS, true>(s, t, now, slot, ability, a).is_none()
        } else {
            (!lost || s.has(t, slot, ability)) && activatable(s, t, now, slot, ability)
        };
        if legal
            && !(prunes
                && printed.map_or_else(
                    || pointless(s, t, slot, ability),
                    |a| has_no_effect(s, t, slot, ability, a),
                ))
        {
            out.push(Opt::Activate { slot, ability })?;
        }
    }
    Ok(())
}

/// The cards `player` owns in the graveyard and exile, in a game with an ability that works in one
/// of these zones (see [CR 113.6b]): "An ability that states which zones it functions in functions
/// only from those zones." A game with an effect that gives cards such an ability is one too. And
/// the top card of their library, where an effect lets them plot it.
///
/// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
#[cold]
#[inline(never)]
fn seldom_used_zones<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let mut cards = plot_top::source(s, t, player).map_or(Bitboard::EMPTY, Bitboard::single);
    if t.can(Capability::ActivatesFromGraveyardOrExile) {
        cards |= s.zone(ZoneKey::Of(player, Zone::Graveyard));
        cards |= s.zone(ZoneKey::Of(player, Zone::Exile));
        cards |= s.emblems_of(player);
    }
    cards
}
