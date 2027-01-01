//! Mana: mana abilities, the payability prefilter and the payment solver (architecture §10,
//! decision D7).
//!
//! Implements: CR 106.4
//!
//! [CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064): "When an effect instructs a
//! player to add mana, that mana goes into a player's mana pool. From there, it can be used to
//! pay costs immediately, or it can stay in the player's mana pool as unspent mana."
//!
//! The solver works over **sources**: permanents whose mana abilities cost only {T} and do
//! nothing but add mana, the lands and rocks implemented, and those whose mana ability costs
//! {T} and sacrificing them, the Treasures. Sources that make the same mana and have no other
//! ability are interchangeable, so they form a **class**, and a plan says how many of each
//! class it taps and how much floating mana of each kind it spends. Plans that leave the same
//! mana floating and sacrifice as many sources differ only in which sources they tap: the
//! solver picks one. Plans that leave different mana floating are a decision, and so is
//! sacrificing more, when it keeps more later costs payable (§10).

mod add;
mod announced;
pub(crate) mod approximate;
mod big_pool;
mod borrowed;
mod changes;
mod colored;
mod colorless;
mod colors;
mod cost_added;
mod counted;
mod devotion;
mod firsts;
mod graveyard;
mod hand;
mod limits;
mod lookahead;
mod manual;
mod monocolored;
mod only_as;
mod outlet;
mod paid_life;
mod pay;
mod pool;
mod price;
mod printed;
mod priority;
mod product;
mod production;
mod raised;
mod remembered;
mod resolved;
mod reveal;
mod sorcery;
pub(crate) use approximate::assumed_payable;
pub(crate) use changes::{
    colors_you_control, could_have_produced, permanent_could_produce, recolored, recolored_kinds,
};
pub(crate) use limits::note_counted;
pub(crate) use remembered::{
    becomes_cast, contains_x, has_colorless_symbol, mark, marks_of, marks_read, may_pay,
};
pub(crate) use reveal::asks as asks_as_it_runs;
pub use vellum_kernel::memos::chosen_color;
mod rich;
mod scan;
mod shared;
mod snow;
mod solver;
mod sources;
mod tapped_x;
mod types;
pub(crate) use tapped_x::being_paid as tapping_x_for_mana;
pub(crate) mod question;
pub(crate) mod toll;
mod units;
mod unspent;

#[cfg(doc)]
use crate::card::ManaColor;
use crate::layout::Layout;
#[cfg(doc)]
use crate::layout::Small;
use crate::state::{ObjectRef, State};
use crate::table::GameTable;
use vellum_card::mana::SymbolCount;

pub use add::add;
pub(crate) use add::{
    add_combination_instruction, add_in_colors_of, add_kept_in_colors, add_kept_instruction,
    add_kept_restricted_instruction, add_milled_symbols, add_of_kind_instruction,
    add_of_one_color_instruction, add_two_colors_instruction, choose_color,
};
pub(crate) use borrowed::{
    activate_at_priority, may_tap as may_tap_for_mana, others_may_tap, possible as may_borrow,
};
pub(crate) use changes::Product as ManaProduct;
pub use changes::changed_land_mana;
pub(crate) use cost_added::add_mana_cost_of;
pub(crate) use graveyard::{
    begin as begin_in_graveyard, makes_mana as makes_mana_in_graveyard,
    offered as offered_in_graveyard,
};
pub(crate) use hand::{activate as activate_in_hand, offered as offered_in_hand};
pub use manual::{ManualOption, manual_options, manual_pay};
pub(crate) use manual::{each_kind, manual_candidates, manual_float};
pub(crate) use monocolored::{
    most_generic, paying_generic, plans as plans_matching, plans_among, reduced as reduced_cost,
};
pub(crate) use outlet::{
    Made, activate_paid as activate_outlet, answer_outlet, evidence_options, evidence_sets,
    floats_first, keeps_own_ability, outlet_decision, outlet_evidence, pick_purpose,
    products as outlet_products,
};
pub(crate) use paid_life::{
    offers as life_offers, pay_at_priority as pay_life_at_priority, possible as may_offer_life,
    spendable as life_for_mana,
};
pub use paid_life::{offers_life_for_mana, takes_last_life};
pub use pay::activate;
pub use pay::pay;
pub(crate) use pay::{discard_hand, pay_from_sources};
pub(crate) use pool::FreeSubstitutes;
pub use pool::Funds;
pub use pool::payable;
pub(crate) use pool::{
    DecisionSources, FundsCell, life_symbols, life_symbols_of_action, pay_unit,
    payable_without_outlets, payers,
};
pub(crate) use price::{mana_price_decision, pay_mana_price, pay_price, payer, price_terms};
pub use printed::{FixedPayment, FixedSource, FixedTap, fixed_payment};
pub use priority::instant_options;
pub(crate) use priority::{
    activate_chosen, begin_instant, costs_a_sacrifice_too, costs_no_other, is_instant,
    is_standalone_activate, options_among, prices_as_paid, waterbend_mana_options,
};
pub(crate) use product::{add_instruction, add_product_instruction};
pub(crate) use production::choose_mana_type;
pub(crate) use remembered::MarksRead;
pub(crate) use remembered::{
    Added, RESTRICTED, Restricted, X_TRIED, added_by_others, limits_mana, plays_from_lands,
    restricted_sources,
};
pub use remembered::{Keyworded, Paying};
pub(crate) use rich::{Outlet, outlets, outlets_for};
pub use scan::plans;
pub(crate) use scan::{Scan, plans_accepting};
pub use shared::standalone_options;
pub(crate) use snow::Floating;
pub use solver::PlanRef;
pub(crate) use solver::Plans;
pub use sources::mana_contribution;
pub(crate) use sources::{ByChanges, colors_available, used_up};
pub(crate) use types::question as type_question;
pub use units::Units;

/// The kinds of mana that are the colors of `source`, a mana ability's source
/// ([`vellum_card::Kinds::ColorsOfThis`]): none for a colorless one, whose ability then makes no
/// mana (see CR 106.5). A source that its cost sacrificed or exiled is read as it last was (see
/// CR 608.2h).
#[cold]
#[inline(never)]
pub(crate) fn colors_of_source<L: Layout>(s: &State<L>, t: &GameTable, source: ObjectRef<L>) -> u8 {
    if s.is_current(source) {
        s.colors(t, source.slot).0
    } else {
        s.last_known(source).map_or(0, |row| row.derived.colors.0)
    }
}

/// The types of mana that the permanent `source` noted last ([`vellum_card::Kinds::LastNoted`]), a
/// bit for each: none for one that has left, whose card is a new object (see CR 400.7).
pub(crate) fn noted_types<L: Layout>(s: &State<L>, source: ObjectRef<L>) -> u8 {
    if s.is_current(source) {
        s.noted_mana(source.slot)
    } else {
        0
    }
}

/// The type of mana that the permanent in `slot` noted last, or `picked`, its player's choice, of
/// several. None where it noted no type.
pub(crate) fn noted_type<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    picked: vellum_card::ManaColor,
) -> Option<vellum_card::ManaColor> {
    let noted = s.noted_mana(slot);
    if noted.is_power_of_two() {
        return vellum_card::ManaColor::ALL
            .get(noted.trailing_zeros() as usize)
            .copied();
    }
    (noted != 0).then_some(picked)
}

/// Whether mana of the kinds and amounts of `amounts`, by [`ManaColor`] index, pays `cost`
/// (X already announced): each of its symbols by mana of a kind it accepts, and the generic
/// part by what is left.
pub(crate) fn amounts_pay(
    amounts: [impl vellum_kernel::UnsignedNumber; KINDS],
    cost: crate::card::ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
) -> bool {
    let mut units = units::Units::<i64>::NONE;
    for (k, &n) in amounts.iter().enumerate() {
        units.add(1 << k, n.to_i64());
    }
    units.pays(cost)
}

/// The kinds of mana, W U B R G and C, as [`ManaColor`] indices.
pub(crate) const KINDS: usize = 6;
/// Classes of interchangeable sources one solve considers in [`Small`]; [`crate::Large`] holds
/// any number.
const CLASSES: usize = 16;

/// How many sources of each class a plan taps, an entry per class: in a layout that holds more
/// classes than [`Small`], an entry per slot, as every class has a member.
type Taps<L> = <L as Layout>::Table<u8, CLASSES>;

/// How many [`rich::Extra`] sources a player may have in `L`: [`CLASSES`] in [`Small`], and one
/// per slot in [`crate::Large`].
#[inline]
pub(super) fn max_extras<L: Layout>() -> usize {
    use vellum_kernel::SlotId;
    if L::Slot::COUNT <= 256 {
        CLASSES
    } else {
        L::Slot::COUNT
    }
}
