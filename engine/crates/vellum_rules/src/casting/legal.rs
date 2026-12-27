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
use crate::state::{CounterKind, State, Zone};
use crate::table::{Capabilities, Capability, GameTable};

use super::costs::{
    From, Only, base_spell_cost, foretold_sets, only_sets, option_sets, x_range_start,
};
use super::delve;
use super::mana_payment;
use super::parts;
use super::targets::costs as target_costs;
use super::targets::{Itself, targetable, x as by_x};
use super::timing::{others_give_instant_speed, sorcery_timing};
use super::{convoke, waterbend};
use cast_condition::{CAST_LIMITS, cast_condition_holds, in_time};
use vellum_kernel::layout::PaymentCost;

mod activation;
mod card_grants;
mod cast_condition;
mod castable;
mod copies;
mod costed;
pub(super) mod free;
pub(super) mod granted;
mod kicked;
mod library_top;
mod opponents;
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

use activation::activation_options;
pub use activation::pointless;
use costed::costed_refusal;
use free::{discard_options, free_options};
pub use library_top::life_cost_for_mana;
pub(super) use library_top::{
    costs_life, face_costs_life, library_least_x, use_library_permission,
};
pub(super) use payment::permitted;
pub use payment::phyrexian_least_life;
use payment::{
    higher_x_is_payable, pays_fallback, pays_with_any_type, pays_without_itself,
    pays_without_spending_mana,
};
use refusal::keep_furthest;
pub(crate) use refusal::refusal;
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
const OBJECT_PAYMENT_KEYWORDS: Keywords = Keywords::DELVE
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
    /// None once found if more classes of sources than [`Funds`] holds: a stall for whatever
    /// needed them.
    funds: OnceCell<Option<Funds<L>>>,
    rich_sources: mana::CastingSources<L>,
    restricted: OnceCell<Option<L::Queue<mana::Restricted<L>, { mana::RESTRICTED }>>>,
    spell_costs: OnceCell<rule_change::SpellCosts<L>>,
    probe: rule_change::CastProbe,
    /// The life that the targets being tried add to the spell's cost ([`super::target_life`]):
    /// 0 but within [`refused_on_face`]'s check of them.
    target_life: std::cell::Cell<u8>,
    /// Whether the cast is offered for as much energy as the spell's mana value
    /// ([`super::counters_for_mana`]), which its mana abilities must leave.
    for_energy: bool,
}

impl<L: Layout, const TARGETS: bool> Situation<L, TARGETS> {
    pub(super) fn of(player: Seat) -> Self {
        Situation {
            player,
            funds: OnceCell::new(),
            rich_sources: OnceCell::new(),
            restricted: OnceCell::new(),
            spell_costs: OnceCell::new(),
            probe: rule_change::CastProbe::new(),
            target_life: std::cell::Cell::new(0),
            for_energy: false,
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
            .get_or_init(|| Funds::of(s, t, self.player).ok())
            .as_ref();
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
#[allow(clippy::too_many_arguments, clippy::too_many_lines)]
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
            rule_change::raised_least_x(s, t, player, face, least)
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
    let least = least.map(|least| rule_change::raised_least_x(s, t, player, face, least));
    // A permission may ask for a larger X than the spell's own text allows.
    let within_max =
        |x| super::costs::within_x_max(s, t, player, Some(slot), face, x).unwrap_or(true);
    if least.is_some_and(|least| least > 0 && !within_max(least.into())) {
        return Some(Refusal::Timing { by: None });
    }
    if let Some(least) = least
        && least > 0
        && !costs.is_empty()
        && !super::parts::among_counters_x_covers(
            s,
            t,
            player,
            slot,
            face,
            costs,
            s.words_of(slot),
            u64::from(least),
        )
    {
        return Some(Refusal::Timing { by: None });
    }
    // Whether `cost` can be paid beside `life` life already paid for symbols of the cost.
    let left_refusal = |x, choice, cost: PaymentCost<L>, life: u16| {
        let cost = super::any_mana::left_as_paid(s, t, player, slot, face, cost);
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
                            .cast_by(s, player)
                            .for_costs(t, face, costs, free),
                    ))
            {
                return Some(Refusal::Mana);
            }
        }
        // CR 601.2h: the player pays the total cost, including any parts funded by earlier parts.
        let payable = if t.can_either(Capability::UsesPermanentToCast, Capability::CardOutlet)
            || mana_payment::takes_from_hand(t, face, costs)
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
            now.reduce_spell_cost(s, t, slot, face, costs, x, base, less)
        };
        let Ok(cost) = cost.and_then(super::costs::fit_cost::<L>) else {
            now.probe.mark_incomplete();
            return Some(Refusal::Mana);
        };
        let refusal = left_refusal(x, choice, cost, 0);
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
        super::cost_choice::spell_refusal(s, t, player, slot, face, base, x, life, &check)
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
    // An emerge or harmonize cost is paid with some permanent's reduction (see CR 702.119a
    // and see CR 702.180a).
    // So is a spell whose caster may give up any number of objects for a lower cost.
    if t.can(Capability::UsesPermanentToCast)
        && let Some(reduces) = super::reduced::reduced(face, costs)
            .map(reduced_cost::Reduction::Object)
            .or_else(|| {
                super::any_number::gives(s, t, player, slot, face)
                    .map(reduced_cost::Reduction::AnyNumber)
            })
    {
        let at = (slot, face_index, face, costs);
        return reduced_cost::refused(s, t, now, at, &base, increase, free, least, reduces);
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
            higher_x_is_payable(s, t, now, face, least, |x| {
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
    let itself = Itself::casting(slot, face_index, costs).costing_more(increase);
    if !targetable(view, t, ability, player, itself, 0, None)
        || (!costs.is_empty()
            && t.can(Capability::ModalSpells)
            && super::modal::entwine_refused(view, t, face, costs, player, itself))
    {
        return Some(Refusal::Target);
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
                higher_x_is_payable(s, t, now, face, least, |x| within_max(x) && payable_at(x))
            })
    {
        return None;
    }
    // Where no target lowers the cost enough, the reason is what the spell costs without them.
    let unpriced = if may_fall { unpriced_refusal() } else { None };
    Some(unpriced.unwrap_or(Refusal::Target))
}

/// Appends the spells `player` can cast now, by card, face and casting options.
#[allow(
    clippy::too_many_lines,
    reason = "one step for each way to cast a card, all behind the same checks"
)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads each face the card may be cast as"
)]
pub(super) fn cast_options<L: Layout, const TARGETS: bool, const SEARCH: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    cards: Bitboard<L::Slot>,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    let cards = if t.can(Capability::LendsLibraryTop) {
        library_top::options_unlent::<L, TARGETS, SEARCH>(s, t, now, cards, from, out)?
    } else {
        cards
    };
    // Cards no face of which may be cast now are left out before collapsing, which saves
    // comparing them: whether one may depends only on its card, which interchangeable cards
    // share, so the cards kept are the same.
    let special = !SEARCH && t.can_either(Capability::Morph, Capability::Split);
    let free_rule = t.can(Capability::AlternativeCostRule);
    // What [`in_time`] reads that no card changes is read once. At sorcery timing it refuses only
    // lands, and otherwise most cards are neither instants nor have flash.
    let priority = matches!(from, From::Priority | From::PriorityFree);
    let at_sorcery_speed = priority && sorcery_timing(s, player);
    let by_face = priority && !others_give_instant_speed(s, t, player);
    let timely = cards.filter(|slot| {
        copies::castable_def(s, t, slot, from).is_some_and(|def| {
            def.face_ixs().any(|f| {
                let face = def.face(f);
                face.playable()
                    && (!SEARCH || face.permits_cast_while_searching())
                    && if at_sorcery_speed {
                        !face.types.intersects(Types::LAND)
                    } else {
                        (!by_face
                            || face.types.intersects(Types::INSTANT)
                            || face.keywords.contains(Keywords::FLASH))
                            && in_time(s, t, now, slot, face, from)
                    }
            }) || (special && special::in_time(s, t, now, slot, def, from))
        })
    });
    // Sneak lifts its spell's timing in its caster's declare blockers step (see CR 702.190a).
    let sneak = !SEARCH && from == From::Priority && window::open(s, t, player);
    let late = window::cards(sneak, s, t, cards & !timely, from);
    // So does a rule that gives them a cost with flash.
    let given = !SEARCH && from == From::Priority && t.can(Capability::KeyedCostRule);
    let late = if given {
        late | granted::at_instant_speed(s, t, player, cards & !timely)
    } else {
        late
    };
    let cards = if !SEARCH && free_rule && from == From::Priority {
        timely | ways::free_at_instant_speed(s, t, player, cards & !timely)
    } else {
        timely
    };
    let cards = cards | late;
    // Each card cast during a search leaves its own place in the library.
    let cards = if SEARCH { cards } else { collapse(s, cards) };
    let shared_ways = Ways::shared(s, t, from);
    Candidates::<L>::extend_options(out, cards, |out, slot| {
        let Some(def) = copies::castable_def(s, t, slot, from) else {
            return Ok(());
        };
        let ways = shared_ways.unwrap_or_else(|| Ways::of(s, t, player, slot, from));
        // The ordinary filter checked timing for single-face cards without special casts.
        // A card admitted only by free flash still needs a timing check for a plain cast.
        let timing_checked = !special
            && def.faces.len() == 1
            && (!(free_rule || sneak || given) || timely.contains(slot));
        let from = ways.from(from);
        let in_own_hand =
            || s.object(slot).zone() == Zone::Hand && s.object(slot).owner() == Some(player);
        for f in def.face_ixs() {
            let face = def.face(f);
            if !face.playable() || SEARCH && !face.permits_cast_while_searching() {
                // A back face that its front's disturb lets be cast from a graveyard.
                if !SEARCH && ways.printed_graveyard && face.casts_disturbed() {
                    graveyard_options(s, t, now, slot, f, ways::disturbed(ways), out)?;
                }
                continue;
            }
            let ways = ways.on_face(s, t, player, slot, f);
            let from = ways.from(from);
            if ways.plain {
                for costs in
                    option_sets::<false>(face, ways.alternative, in_own_hand, |condition| {
                        crate::interpret::holds_for(s, t, slot, player, condition)
                    })
                {
                    if ways.permitted(s, t, player, slot, face, costs)
                        && refused_on_face(
                            s,
                            t,
                            now,
                            slot,
                            f,
                            face,
                            costs,
                            from,
                            ways.increase,
                            timing_checked,
                            &mut false,
                        )
                        .is_none()
                    {
                        out.push(Opt::Cast {
                            slot,
                            face: f,
                            costs,
                        })?;
                    }
                }
            } else if ways.foretold() {
                foretold_options(s, t, now, slot, f, ways, from, out)?;
            }
            if sneak && ways.plain && !ways.alternative {
                window::options(s, t, now, slot, f, face, ways, &in_own_hand, out)?;
            }
            granted::options(s, t, now, slot, f, face, ways, from, &in_own_hand, out)?;
            if free_rule || ways.has_extra() {
                if free_rule && ways.may_be_free() {
                    free_options(s, t, now, slot, f, ways, from, &in_own_hand, out)?;
                }
                if ways.casts_from_graveyard() {
                    graveyard_options(s, t, now, slot, f, ways, out)?;
                }
                match ways.only {
                    None => {}
                    Some(only @ (Only::Option(_) | Only::GivenMadness)) => {
                        only_options(s, t, now, slot, f, from, only, out)?;
                    }
                    Some(Only::Discard) => discard_options(s, t, now, slot, f, from, out)?,
                }
            }
        }
        if special {
            special::options(s, t, now, slot, def, ways, from, out)?;
        }
        Ok(())
    })
}

/// Appends the casts of `face` with any printed or granted escape cost or printed flashback
/// cost and the allowed additional costs. Out of line: only a card that has one comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn graveyard_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let meets_condition = |condition: &crate::card::Condition| {
        crate::interpret::holds_for(s, t, slot, now.player, condition)
    };
    for costs in ways.graveyard_sets(def_face, t.keyed_grants(), &meets_condition) {
        if refused(s, t, now, slot, face, costs, From::Priority, 0).is_none() {
            out.push(Opt::Cast { slot, face, costs })?;
        }
    }
    Ok(())
}

/// Appends the casts of `face` for its alternative cost `only`, with any of the face's
/// additional costs, that miracle's or madness's triggered ability offers ([`only_sets`]).
/// Out of line: only that ability's resolution comes here.
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn only_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    from: From,
    only: Only,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let def_face = s.copiable(slot).turned(t, face).face(t);
    for costs in only_sets(t, def_face, only) {
        if refused(s, t, now, slot, face, costs, from, 0).is_none() {
            out.push(Opt::Cast { slot, face, costs })?;
        }
    }
    Ok(())
}

/// Appends the casts of a foretold card's `face` for its foretell cost, with any of its
/// additional costs ([`foretold_sets`]). Out of line: only a foretold card comes here.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn foretold_options<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    ways: Ways,
    from: From,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let player = now.player;
    let Some(status) = super::start::foretold(s, t, player, slot, face) else {
        return Ok(());
    };
    let def_face = s.copiable(slot).turned(t, face).face(t);
    let sets = foretold_sets(t, status, def_face, |condition| {
        crate::interpret::holds_for(s, t, slot, player, condition)
    });
    for costs in sets {
        if refused(s, t, now, slot, face, costs, from, ways.increase).is_none() {
            out.push(Opt::Cast { slot, face, costs })?;
        }
    }
    Ok(())
}

/// Whether `player` could cast the card in `slot` for its miracle cost now, as miracle's
/// triggered ability would offer it, whatever its targets: what the rollout policy reads
/// before it reveals a card with miracle. A card it cannot tell about is castable.
pub fn miracle_payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    let now = Situation::<L, false>::of(player);
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    let only = Some(Only::Option(crate::card::OptionKind::Miracle));
    let from = From::resolution(crate::card::CastTerms::PLAIN, only);
    let found = cast_options::<L, false, false>(s, t, &now, Bitboard::single(slot), from, &mut out);
    found.is_err() || now.complete().is_err() || !out.is_empty()
}

/// Appends the spells and abilities a player may cast or activate, none while a spell with
/// split second is on the stack (`activation_options` takes back the casts, see [`split_second`]).
pub(crate) fn priority_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let now = Situation::of(player);
    cast_options::<L, true, false>(s, t, &now, cast_sources(s, t, player), From::Priority, out)?;
    activation_options(s, t, &now, out)?;
    if t.can(Capability::Preparation) {
        preparation::casts(s, t, &now, out)?;
    }
    now.complete()?;
    Ok(())
}

/// Spells and abilities whose costs `player` could pay at instant speed on another
/// player's turn. A response's target may only appear after the other player acts.
///
/// Under see [CR 117.1a], "A player may cast an instant spell any time they have priority."
/// Under [CR 118.3], "A player can't pay a cost without having the necessary resources
/// to pay it fully."
///
/// [CR 117.1a]: https://yawgatog.com/resources/magic-rules/#R1171a
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub fn payable_responses<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    debug_assert_ne!(s.turn().active(), player);
    // A spell or ability with no legal target yet still counts.
    let now = Situation::<L, false>::of(player);
    let mut out = Default::default();
    cast_options::<L, false, false>(
        s,
        t,
        &now,
        cast_sources(s, t, player),
        From::Priority,
        &mut out,
    )?;
    activation_options(s, t, &now, &mut out)?;
    if t.can(Capability::Preparation) {
        preparation::casts(s, t, &now, &mut out)?;
    }
    now.complete()?;
    Ok(out)
}
