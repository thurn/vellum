//! Casting spells and activating abilities as an explicit machine (architecture §7.4): announce,
//! face, alternative and additional costs, X, targets, total cost, payment plan, payment.
//!
//! Implements: CR 118.3, CR 601, CR 602.2, CR 602.5
//!
//! [CR 601.2](https://yawgatog.com/resources/magic-rules/#R6012): "To cast a spell is to take
//! it from where it is (usually the hand), put it on the stack, and pay its costs, so that it
//! will eventually resolve and have its effect. ... If a player is unable to comply with the
//! requirements of a step listed below while performing that step, the casting of the spell
//! is illegal; the game returns to the moment before the casting of that spell was proposed".
//!
//! Spells that cannot be paid for or targeted are never offered, and every step offers only
//! answers that leave the rest completable, so the machine never has to rewind.

mod activation_payment;
pub(crate) mod added_part;
mod adventure;
mod any_mana;
mod any_number;
mod assist;
mod card_stats;
mod chosen_opponent;
pub(crate) mod color_for_life;
mod commander;
mod convoke;
pub(crate) mod cost_choice;
mod costs;
mod counter_exile;
mod counters_for_less;
mod counters_for_mana;
mod cycled;
mod delve;
mod departed;
mod dilemma;
mod disturb;
mod divide;
mod exile_offer;
mod exile_return;
mod exiled;
mod expend;
mod extra_payments;
mod for_objects;
pub(crate) mod gift;
mod given_blitz;
mod given_evoke;
mod given_offspring;
mod given_replicate;
mod graveyard;
mod in_progress;
pub(crate) use in_progress::is_casting_with;
mod keyed;
pub(crate) mod land;
mod legal;
pub(crate) use legal::spare_moved;
mod life_for_less;
mod life_for_mana;
mod linked_exile;
mod mana_payment;
mod mandatory;
pub(crate) use mana_payment::OpenPlans;
pub(crate) mod modal;
mod omen;
mod one_spell;
mod option_triggers;
pub(crate) mod outlets;
pub(crate) mod owed;
pub(crate) mod own_mana_cost;
pub(crate) mod parts;
pub(crate) mod pay_more_for_counters;
pub mod payment;
pub(crate) mod payment_keywords;
pub(crate) mod permit;
pub use permit::allows_face;
mod phyrexian;
mod plotted_spell;
mod power_up;
mod random_mode;
mod reduced;
pub(crate) mod repeated;
mod replicate;
mod spent;
pub(crate) mod splice;
mod stack;
pub mod start;
mod steps;
pub(crate) use steps::announce_chosen;
pub use steps::x_unannounced;
mod strive;
mod target_life;
mod targeted;
pub(crate) mod targets;
mod terms;
mod timing;
mod to_hand;
mod waterbend;
mod x_from_cost;
pub(crate) use x_from_cost::spell_paid;
mod x_options;
pub(crate) use x_options::affordable_x_options;

pub use any_number::giving_up_any_number;
pub use commander::commander_life_cost;
pub use convoke::card_pays as pays_with_objects;
pub use cost_choice::{cost_alternative, cost_alternatives};
pub(crate) use costs::x_range_start;
pub use costs::{
    activation_costs_nothing, activation_mana, cast_payable, changed_cost_with,
    choosing_emerge_sacrifice, chosen_cost_being_paid, cost_asked_elsewhere, cost_being_cast,
    cost_from_exile, cost_in_hand, costs_in_hand_change, objects_being_chosen,
};
pub(crate) use counter_exile::exile_with_counters_as_resolves;
pub(crate) use cycled::is_being_cycled;
pub(crate) use delve::card_pays as pays_with_delve;
pub(crate) use departed::settle as settle_departed;
pub(crate) use divide::announced_total;
pub use divide::divides_among;
pub(crate) use exile_offer::offer_exile_as_resolves;
pub(crate) use exile_return::exile_and_return_as_resolves;
pub use exiled::castable_from_exile;
pub(crate) use exiled::once_per_type::start as start_cast_once_per_type;
pub(crate) use exiled::{
    discount as exiled_discount, lands as exiled_lands, snow_as_any_color_from_exile,
    spells_in_exile,
};
pub(crate) use graveyard::counter_entering;
pub use graveyard::graveyard_life_cost;
pub(crate) use graveyard::outside::offer as offer_outside;
pub(crate) use graveyard::types_to_come;
pub(crate) use graveyard::{answer_which, ask_which, which_decision};
pub(crate) use legal::their_hand::opponents_lands;
pub use legal::their_hand::{cost_from_their_hand, playable_from_their_hand};
pub(crate) use legal::their_library::{
    lands as their_library_lands, opponents as opponents_whose_library_plays,
};
pub use legal::{
    Action, Failure, castable_from_graveyard, life_cost_for_amount, life_cost_for_mana,
    miracle_payable, only_aftermath_from_graveyard, payable_responses, phyrexian_least_life,
    pointless, why,
};
pub(crate) use legal::{
    can_forecast, lacks_only_mana, priority_options, refusal, why::special_action_failure,
};
pub(crate) use linked_exile::exile_linked_as_resolves;
pub(crate) use parts::raise_foraged;
pub use parts::{beheld_now, exiles_what_is_beheld, mana_before_parts, may_tap_more};
pub use parts::{choosing_materials, exact_total_being_paid, shared_type::share_creature_type};
pub use payment::{forage_objects, offered_costs};
pub(crate) use payment::{pay_mana_cost_or_sacrifice, pay_reduced_mana_cost_or_sacrifice};
pub(crate) use plotted_spell::plot_as_resolves;
pub(crate) use replicate::{cast_amount, entering_kicks, kicks, times_kicked};
pub(crate) use spent::{
    carry_mana_spent, copies_as_it_enters, mana_sources, pays as spent_pays, remember_mana_sources,
    remember_mana_spent,
};
pub use spent::{converge_x, sacrifice_x};
pub(crate) use stack::{
    buyback_paid, finish_inset, finish_resolving, gain_rebound, leave_stack, rebound_may_ask,
    unstack,
};
pub use start::permission_met;
pub(crate) use start::{affinity_by_permission, increased_by_permission, search_cast_options};
pub(crate) use steps::{
    begin_activate, begin_cast, cast_before, decision, from_elsewhere, note_played, perform,
    target_spec,
};
pub(crate) use targeted::{NewTargets, copy_chosen, targeted, targets_chosen, top_targeted};
pub use targets::random::cost_awaits_draw;
pub use targets::together::{Together, Total, targets_together};
pub(crate) use targets::{
    Itself, TargetSet, changed_targets, choose_new_at, chosen_type, have_a_single_target, may_keep,
    new_targets, player_matches, selectable_targets, spells, still_legal, still_legal_for_spec,
    target_trigger,
};
pub use targets::{target_takes, target_tone};
pub(crate) use timing::{activated as ability_origin, instant_speed, sorcery_timing};
pub use waterbend::waterbends;
