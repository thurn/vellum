//! Mana abilities activated on their own at priority, rather than by a payment's plan.
//!
//! Implements: none. Offers the activations of CR 605.3, which `mana::pay` implements.

use crate::bitboard::Bitboard;
use crate::card::{Ability, ChosenKind, CostAction, ManaColor, ManaCost, ManaSet, ObjectAbility};
use crate::casting::added_part::{Owed, around_mana};
use crate::continuous::ability_cost::{Begins, is_raised, mana_life_added};
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{Derived, Pending, State};
use crate::table::{
    Capability, FaceFacts, GameTable, counted_removal, has_dynamic_kinds, has_price,
    is_bare_mana_price, is_consumed, is_consumed_with_mana_price, is_effect_tap_mana,
    is_energy_price, is_exert_price, is_instant_mana, is_life_price, is_outlet_mana, is_planned,
    is_simple, is_sorcery_mana, is_tap_for_mana, is_tap_with_mana_price, is_untap_with_mana_price,
    put_counter, removed_counter, reveal_mana, tap_x_mana,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::reference::Permanent;

use super::pool::{Funds, FundsCell};
use super::production::activate_product;
use super::raised::{
    can_activate, is_counter_mana_now, is_raised_mana, is_toll_mana_now, outlet_has_price,
};
use super::remembered::Paying;
use super::solver::lowest_kind;
use super::sources::{allowed, can_tap, controlled, is_alternative, sacrifice_without_tap, source};

mod activations;
use activations::{add_activations, tapped_sacrifice};

/// A source with an ability planned in sequence ([`is_planned`]: one with a price, a condition
/// or a limit, for example), a dynamic choice of kinds or restricted mana of several terms
/// offers its tap abilities individually. The plain scan ([`source`]) finds nothing for a
/// permanent with a planned ability, so its other abilities would be missing without this, as
/// the {G} of "{T}: Add {G}" beside "{T}: Add {G}{G}{G}{G}. Activate only if ..." was.
#[cold]
#[inline(never)]
fn needs_ability_options<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    s.abilities(t, slot).any(|(ability, a)| {
        is_planned(a)
            || has_dynamic_kinds(a)
            || is_restricted_product(a)
            || super::limits::is_limited_loan(s, t, ability, a)
    }) || (t.can(Capability::ActivationTax) && super::limits::is_taxed(s, t, slot))
}

/// Whether `a` is a restricted tap-for-mana ability producing a color in `colors`.
fn is_restricted_tap(a: &Ability, colors: u8) -> bool {
    is_tap_for_mana(a)
        && a.spend().is_some()
        && !a.timing().needs_priority()
        && a.produces().colors & colors != 0
}

/// Whether `a` taps for restricted mana of several terms, as "{T}: Add two mana in any
/// combination of colors. Spend this mana only to cast Lesson spells." does.
fn is_restricted_product(a: &Ability) -> bool {
    is_tap_for_mana(a) && a.spend().is_some() && a.produces() == ManaSet::NONE
}

/// A tap ability offered by ability index because it has a product the
/// plain mana options cannot express, a condition the plain sources do not read ("Activate
/// only if ..."), counts the cards its cost reveals ([`reveal_mana`]), or shares a source that needs individual options.
fn is_tap_product(a: &Ability, individual: bool) -> bool {
    !a.timing().needs_priority()
        && (is_restricted_product(a)
            || is_effect_tap_mana(a)
            || reveal_mana(a).is_some()
            || (is_simple(a)
                && (individual || a.produces() == ManaSet::NONE || a.condition().is_some())))
}

/// The kinds of mana that the mana abilities of the basic land types of the permanent in `slot`
/// make for {T} and no mana, where `player` can activate them now.
fn intrinsic_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &crate::state::Derived<L>,
) -> u8 {
    if can_tap(s, t, player, slot, d)
        && !is_raised(s, t, player, slot, &vellum_card::INTRINSIC_MANA[0])
        && super::toll::can_pay_added(s, t, player, slot)
    {
        s.intrinsic_mana(t, slot)
    } else {
        0
    }
}

/// Whether the permanent in `slot` taps for the mana of a basic land type for life that a static
/// ability adds to the cost, which [`source`] leaves to the planner of priced abilities.
#[inline]
fn taps_for_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &crate::state::Derived<L>,
) -> bool {
    mana_life_added(s, t, slot) > 0 && intrinsic_now(s, t, player, slot, d) != 0
}

fn has_tap_product<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &crate::state::Derived<L>,
) -> bool {
    if !can_tap(s, t, player, slot, d) {
        return false;
    }
    let individual = needs_ability_options(s, t, slot);
    s.abilities(t, slot).any(|(ability, a)| {
        is_tap_product(a, individual)
            && !is_raised(s, t, player, slot, a)
            && super::toll::can_pay_added(s, t, player, slot)
            && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
            && !super::limits::used_up(s, t, slot, ability, a)
    })
}

/// Whether the source can be tapped or untapped for this ability at priority when its mana price
/// is payable, or need be neither ([`prices_untapped`]). The cost may also sacrifice or exert
/// the source.
fn is_mana_priced(a: &Ability) -> bool {
    !a.timing().needs_priority()
        && (is_tap_with_mana_price(a) || is_untap_with_mana_price(a) || prices_untapped(a))
}

/// Whether the price of a mana ability neither taps nor untaps its source: it is mana alone, or
/// mana and the sacrifice or exile of the source. Or whether it is mana and a number of counters
/// that the ability's controller says ([`counted_removal`]), whose source
/// [`super::counted::source_pays`] judges.
fn prices_untapped(a: &Ability) -> bool {
    is_bare_mana_price(a)
        || is_consumed_with_mana_price(a)
        || (!a.cost().mana.is_zero() && counted_removal(a).is_some())
}

/// The payment of the price of the mana ability `a` of the permanent in `slot`, less its other costs.
pub(super) fn price_payment<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &Ability,
) -> Paying<L> {
    let toll = super::toll::Toll::of(s, t, slot, a);
    Paying::activating(s, t, slot, super::remembered::Keyworded::No)
        .owing_all(toll)
        .activating_ability(a)
        .beginning(s, t, slot)
        .pricing()
}

/// The mana ability `ability` of the permanent in `slot`, whose price is being paid.
pub(super) fn priced_ability<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> &'static Ability {
    s.abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("the mana ability being activated")
}

/// The mana that activating the mana ability `a` of the permanent in `slot` costs `player`, with
/// `x` announced for the {X} it may have ([`super::announced`]), if it `begins` then.
#[allow(clippy::too_many_arguments)]
pub(super) fn mana_price<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    x: u8,
    begins: Begins,
) -> ManaCost {
    let price = crate::continuous::ability_cost::reduced_mana_at(s, t, player, slot, a, x, begins);
    crate::continuous::rule_change::spends_on_ability(s, t, player, slot, ability).matched(price)
}

/// The mana a player can spend on the price once any symbols paid with life are removed: any of these
/// costs ([`crate::continuous::rule_change::SpendsToActivate::ways`]).
pub(crate) fn prices_as_paid<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    price: ManaCost,
) -> impl Iterator<Item = ManaCost> {
    let spends = crate::continuous::rule_change::spends_on_ability(s, t, player, slot, ability);
    spends.ways(spends.matched(price))
}

#[allow(clippy::too_many_arguments)]
fn is_mana_priced_now<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
    words: &crate::card::Words,
    funds: &FundsCell<L>,
) -> bool {
    if !is_mana_priced(a)
        || !super::counted::source_pays(s, t, player, slot, a)
        || !super::toll::can_pay(s, t, player, slot, a)
        || !allowed(s, t, slot, a, player, || *words)
    {
        return false;
    }
    // An X may be 0.
    let price =
        crate::continuous::ability_cost::reduced_mana_at(s, t, player, slot, a, 0, Begins::Now);
    funds
        .get_or_init(|| Funds::of(s, t, player))
        .as_ref()
        .is_ok_and(|f| {
            super::price::pays(
                s,
                t,
                f,
                player,
                price,
                Bitboard::single(slot),
                (slot, ability, a),
            )
        })
}

fn has_mana_priced<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    d: &crate::state::Derived<L>,
    funds: &FundsCell<L>,
) -> bool {
    let tap = can_tap(s, t, player, slot, d);
    let untap = !tap && super::sources::can_untap(s, t, player, slot, d);
    s.abilities(t, slot).any(|(ability, a)| {
        if t.can(Capability::ActivationTax) && is_raised(s, t, player, slot, a) {
            return !a.timing().needs_priority()
                && !is_outlet_mana(a)
                && can_activate(s, t, player, slot, (ability, a), funds);
        }
        ((tap && is_tap_with_mana_price(a))
            || (untap && is_untap_with_mana_price(a))
            || prices_untapped(a))
            && !super::limits::used_up(s, t, slot, ability, a)
            && is_mana_priced_now(
                s,
                t,
                player,
                slot,
                ability,
                a,
                &s.ability_words(t, slot, ability),
                funds,
            )
    })
}

/// The standalone mana activations offered at priority, under manual payment or to the player
/// [`crate::Profile::taps_mana`] names
/// (see [CR 605.3a](https://yawgatog.com/resources/magic-rules/#R6053a)): "A player may activate
/// an activated mana ability whenever they have priority". Otherwise tapping ahead of a
/// payment is dominated by tapping during it (§10), so nothing is offered.
///
/// One per kind of mana each available source makes, of each set of interchangeable objects
/// (§7.2), not of each class of sources: a player taps the permanent they mean, an Island
/// rather than the Mox Sapphire that makes the same mana. A list these would fill takes as
/// many as fit: tapping ahead is never needed, as a payment taps for itself.
pub(super) fn standalone_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let sources = crate::engine::collapse(s, standalone_sources(s, t, player));
    add_activations::<L, true>(s, t, player, out, sources);
    if t.can(Capability::HandMana) {
        super::hand::options(s, t, player, out);
    }
    if t.can(Capability::GraveyardMana) {
        super::graveyard::options(s, t, player, out);
    }
    if super::paid_life::possible(t) {
        super::paid_life::options(s, t, player, out);
    }
}

/// The permanents with a mana ability that `player` could activate now, whether or not they have
/// priority, but for outlets ([`is_outlet_mana`]).
fn standalone_sources<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let mana_changes = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let priced = t.can(Capability::PricedMana);
    let rich = priced || t.can(Capability::ManaChanges);
    let funds = std::cell::OnceCell::new();
    let alternatives = t.can(Capability::SacrificeAlternative);
    unlocked(s, t, player, |slot, d| {
        source(s, t, player, slot, d).is_some()
            || (mana_changes && super::changes::standalone_kinds(s, t, player, slot, d) != 0)
            || (alternatives && sacrifice_without_tap(s, t, player, slot).is_some())
            || (rich && has_tap_product(s, t, player, slot, d))
            || taps_for_life(s, t, player, slot, d)
            || (priced && has_mana_priced(s, t, player, slot, d, &funds))
            || (priced
                && s.abilities(t, slot).any(|(ability, a)| {
                    is_counter_mana_now(s, t, player, slot, ability, a)
                        || is_toll_mana_now(s, t, player, slot, ability, a)
                }))
    })
}

/// The activations of mana abilities of the permanents `among` that an instruction can have `player`
/// carry out ([`vellum_card::PlayersEffect::ActivateManaAbilityOfEach`]). The player has no priority
/// then, so an ability activated "only as an instant" is none of them.
#[cold]
#[inline(never)]
pub(crate) fn options_among<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    among: Bitboard<L::Slot>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    // One whose only mana is restricted makes it here too: whoever adds the mana may spend it.
    let restricted = if t.can(Capability::RemembersMana) {
        unlocked(s, t, player, |slot, d| {
            among.contains(slot) && super::remembered::restricted_kinds(s, t, player, slot, d) != 0
        })
    } else {
        Bitboard::EMPTY
    };
    let sources = (standalone_sources(s, t, player) & among) | restricted;
    let sources = crate::engine::collapse(s, sources);
    add_activations::<L, true>(s, t, player, &mut out, sources);
    if t.can(Capability::ManaOutlet) {
        list_instant_options(s, t, player, &mut out, false, Some(among))?;
    }
    Ok(out)
}

/// The mana abilities `player` may activate only while they have priority
/// ([`is_instant_mana`]), one option for each, for each set of interchangeable permanents
/// (§7.2). The mana solver never activates such an ability, so it is offered here whatever
/// the profile: "Activate only as an instant" lets it be activated at priority alone
/// (see [CR 117.1a]): "A player may cast an instant spell any time they have priority." A game
/// whose cards have none pays one test of the table.
///
/// [CR 117.1a]: https://yawgatog.com/resources/magic-rules/#R1171a
pub fn instant_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if !t.can_either(Capability::InstantMana, Capability::ManaOutlet) {
        return Ok(());
    }
    list_instant_options(s, t, player, out, t.can(Capability::InstantMana), None)
}

/// [`instant_options`] in a game whose cards have an instant-only mana ability or an outlet, with the
/// former if `has_instant`, and of the permanents `among` alone where it names some.
/// Out of line.
#[cold]
#[inline(never)]
fn list_instant_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
    has_instant: bool,
    among: Option<Bitboard<L::Slot>>,
) -> Result<(), Full> {
    let has_outlet = t.can(Capability::ManaOutlet);
    let funds = std::cell::OnceCell::new();
    let funds = &funds;
    // Each of a permanent's abilities: its own, a merged card's, and one granted or lent to it.
    // Few faces have an ability that is offered here, and a fact of the face says which.
    let abilities =
        |slot: L::Slot| super::sources::abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap);
    let offered = |slot: L::Slot, ability: ObjectAbility, a: &'static Ability| {
        // What the ability is first, which rules out nearly every one, then whether it
        // may be activated now.
        let is_instant = has_instant && (is_instant_mana(a) || tap_x_mana(a).is_some());
        let is_outlet = has_outlet && is_outlet_mana(a);
        ((is_instant || is_outlet)
            && can_activate_listed(s, t, player, slot, (ability, a), is_instant, funds))
            || (has_instant
                && is_sorcery_mana(a)
                && super::sorcery::can_activate(s, t, player, slot, (ability, a), funds))
    };
    // The loops are written out: through `filter`, whether the compiler inlined the iterator
    // changed with unrelated code, and cost the champion benchmark 0.3% of its instructions.
    let objects = unlocked(s, t, player, |slot, _| {
        if among.is_some_and(|among| !among.contains(slot))
            || !super::sources::has_abilities_if(s, t, slot, FaceFacts::has_mana_beyond_tap)
        {
            return false;
        }
        for (ability, a) in abilities(slot) {
            if offered(slot, ability, a) {
                return true;
            }
        }
        false
    });
    Candidates::<L>::extend_options(out, crate::engine::collapse(s, objects), |out, slot| {
        for (ability, a) in abilities(slot) {
            if offered(slot, ability, a) {
                out.push(Opt::Activate { slot, ability })?;
            }
        }
        Ok(())
    })
}

/// Whether `player` can activate now `ability` of the permanent in `slot`, `a`, an instant-only mana
/// ability if `is_instant`, or else an outlet.
#[cold]
#[inline(never)]
fn can_activate_listed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    (ability, a): (ObjectAbility, &Ability),
    is_instant: bool,
    funds: &FundsCell<L>,
) -> bool {
    if (!is_instant && has_price(a)) || is_raised(s, t, player, slot, a) {
        return can_activate(s, t, player, slot, (ability, a), funds);
    }
    let can_pay_tap =
        !a.cost().does(CostAction::Tap) || can_tap(s, t, player, slot, s.derived(slot));
    can_pay_tap
        && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
        && !super::limits::used_up(s, t, slot, ability, a)
        && (is_instant || super::outlet::can_pay(s, t, player, slot, ability, a))
        && super::tapped_x::can_pay(s, t, player, slot, (ability, a))
}

/// Whether the cost of the mana ability `ability` of the permanent in `slot` takes no mana and no other
/// object, so that activating it leaves the other permanents' abilities as they are.
pub(crate) fn costs_no_other<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    let a = priced_ability(s, t, slot, ability);
    a.cost().mana.is_zero() && !is_outlet_mana(a) && !is_raised(s, t, s.controller(slot), slot, a)
}

/// Activates `ability` of `permanent` on its own at priority. An instant-only ability
/// ([`is_instant_mana`]) that adds mana of any one color asks before paying its costs:
/// what paying shows changes none of the colors the player may choose.
pub(crate) fn begin_instant<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
) -> Result<(), Full> {
    let permanent = crate::zones::tokens::stack::split_permanent(s, sink, permanent)?;
    let slot = permanent.slot();
    let printed = s
        .abilities(t, slot)
        .find(|&(a, _)| a == ability)
        .map(|(_, a)| a)
        .expect("an ability offered");
    // See CR 117.3c: "If a player has priority when they ... activate an ability ..., that player
    // receives priority afterward."
    s.reset_passes();
    super::limits::mark_used(s, t, slot, ability, printed)?;
    let player = super::shared::activator(s, t, slot, printed);
    if is_raised(s, t, player, slot, printed)
        || (is_outlet_mana(printed) && outlet_has_price(s, t, player, slot, printed))
    {
        return super::price::begin_priced(s, t, sink, permanent, ability, printed);
    }
    if t.can(Capability::PricedMana) && (is_mana_priced(printed) || is_sorcery_mana(printed)) {
        return super::price::begin_priced(s, t, sink, permanent, ability, printed);
    }
    if t.can(Capability::PricedMana)
        && (removed_counter(printed).is_some()
            || put_counter(printed).is_some()
            || counted_removal(printed).is_some()
            || is_life_price(printed)
            || is_energy_price(printed)
            || is_exert_price(printed))
    {
        return activate_product(s, t, sink, permanent, ability, printed, 0);
    }
    activate_unpriced(s, t, sink, permanent, ability, printed)
}

/// Goes on with an activation at priority once the mana of its cost is paid: pays the rest of its
/// cost and adds its mana, with `x` announced for the ability. An outlet and an instant-only
/// ability ask what they ask without one.
pub(super) fn activate_paid<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    x: u8,
) -> Result<(), Full> {
    let player = s.controller(permanent.slot());
    if let Some(owed) = Owed::of(s, t, player, permanent.slot(), printed) {
        return around_mana(s, t, sink, permanent, &owed, &mut |s, sink| {
            activate_the_rest(s, t, sink, permanent, ability, printed, x)
        });
    }
    activate_the_rest(s, t, sink, permanent, ability, printed, x)
}

/// [`activate_paid`] once what other permanents add to the cost is paid.
fn activate_the_rest<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
    x: u8,
) -> Result<(), Full> {
    if is_outlet_mana(printed)
        || is_instant_mana(printed)
        || reveal_mana(printed).is_some()
        || tap_x_mana(printed).is_some()
    {
        activate_unpriced(s, t, sink, permanent, ability, printed)
    } else {
        activate_product(s, t, sink, permanent, ability, printed, x)
    }
}

/// Pays the cost of an activation at priority that has no mana in it, and adds its mana, asking
/// for the permanents or the color it must.
fn activate_unpriced<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    printed: &'static Ability,
) -> Result<(), Full> {
    let slot = permanent.slot();
    if is_outlet_mana(printed) {
        return super::outlet::begin_outlet(s, t, sink, permanent, ability, printed);
    }
    if let Some(reveals) = reveal_mana(printed) {
        return super::reveal::activate(s, t, sink, permanent, (ability, printed), reveals);
    }
    if let Some(chosen) = tap_x_mana(printed) {
        return super::tapped_x::activate(s, t, sink, permanent, (ability, printed), chosen);
    }
    if printed.is_effect_mana()
        || is_tap_product(printed, true)
        || super::shared::activator(s, t, slot, printed) != s.controller(slot)
    {
        return activate_product(s, t, sink, permanent, ability, printed, 0);
    }
    let (kinds, consume) = (printed.produces().colors, is_consumed(printed));
    if kinds.is_power_of_two() {
        let color = ManaColor::ALL[lowest_kind(kinds)];
        let which = super::pay::Which::Named(ability);
        if printed.spend().is_some() {
            return super::pay::activate_as::<L, true>(
                s, t, sink, permanent, color, consume, which, None,
            );
        }
        return super::pay::activate_as::<L, false>(
            s, t, sink, permanent, color, consume, which, None,
        );
    }
    s.ask(Pending::ManaColor { slot, ability });
    Ok(())
}

/// Activates the mana ability [`Pending::ManaColor`] asked about, of `permanent`, for the
/// color the answer `opt` names.
pub(crate) fn activate_chosen<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    ability: ObjectAbility,
    opt: Option<Opt<L>>,
) -> Result<(), Full> {
    let ChosenValue::Color(colors) = crate::interpret::catalog::value(ChosenKind::Color, opt)
    else {
        unreachable!("a color among a color's candidates");
    };
    let color = ManaColor::ALL[lowest_kind(colors.0)];
    let (consume, restricted) = s
        .abilities(t, permanent.slot())
        .find(|&(id, _)| id == ability)
        .map_or((false, false), |(_, p)| {
            (is_consumed(p), p.spend().is_some())
        });
    let which = super::pay::Which::Named(ability);
    if restricted {
        return super::pay::activate_as::<L, true>(
            s, t, sink, permanent, color, consume, which, None,
        );
    }
    super::pay::activate_as::<L, false>(s, t, sink, permanent, color, consume, which, None)
}

/// Whether `ability` of the permanent in `slot` is a standalone mana ability offered as
/// `Opt::Activate` only to a seat `Profile::floats_for` names: a sacrifice alternative, a
/// `{T}`-only multi-term mana ability, a mana-priced mana ability, or one of a card in a graveyard.
pub(crate) fn is_standalone_activate<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    // Only a permanent is sacrificed for mana (see CR 701.21a: "To sacrifice a permanent, its
    // controller moves it from the battlefield directly to its owner's graveyard"), and only a
    // permanent has derived characteristics, which these checks read: a card activating an
    // ability from a hand or a graveyard has neither.
    (s.object(slot).on_battlefield()
        && (is_alternative(s, t, slot, ability)
            || (t.can(Capability::SacrificeAlternative) && {
                let player = s.controller(slot);
                sacrifice_without_tap(s, t, player, slot).is_some_and(|(id, _)| id == ability)
                    || ((s.has_mana_changes() || needs_ability_options(s, t, slot))
                        && source(s, t, player, slot, s.derived(slot)).is_none()
                        && tapped_sacrifice(s, t, player, slot) == Some(ability))
            })))
        || super::graveyard::is_ability(s, t, slot, ability)
        || super::borrowed::offers(s, t, slot, ability)
        || (t.can_either(Capability::PricedMana, Capability::ManaChanges)
            && s.abilities(t, slot).any(|(a, printed)| {
                a == ability
                    && (is_mana_priced(printed)
                        || removed_counter(printed).is_some()
                        || put_counter(printed).is_some()
                        || counted_removal(printed).is_some()
                        || is_life_price(printed)
                        || is_energy_price(printed)
                        || is_exert_price(printed)
                        || is_raised_mana(s, t, slot, printed)
                        || is_tap_product(
                            printed,
                            printed.produces() != ManaSet::NONE
                                && needs_ability_options(s, t, slot),
                        ))
            }))
        || (t.can(Capability::RemembersMana)
            && s.abilities(t, slot).any(|(a, p)| {
                // The unrestricted mana may come from a land type alone (see CR 305.6).
                let plain = s.abilities(t, slot).filter(|(_, o)| is_simple(o));
                let intrinsic = s.intrinsic_mana(t, slot);
                let kinds = plain.fold(intrinsic, |kinds, (_, o)| kinds | o.produces().colors);
                a == ability && is_restricted_tap(p, kinds)
            }))
}

/// Whether another permanent adds a sacrifice to the cost of `ability` of the permanent in `slot`
/// ([`crate::continuous::ability_cost_part`]).
pub(crate) fn costs_a_sacrifice_too<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    crate::continuous::ability_cost_part::possible(t)
        && s.object(slot).on_battlefield()
        && s.abilities(t, slot).any(|(id, a)| {
            id == ability
                && crate::continuous::ability_cost_part::adds(s, t, s.controller(slot), slot, a)
        })
}

/// Whether `ability` of the permanent in `slot` is a mana ability that priority offers as an
/// option of its own, which [`begin_instant`] activates rather than the casting steps: one
/// activated only as an instant, a `{T}`-only multi-term or mana-priced mana ability, or one
/// that sacrifices a source that also makes mana for {T} alone ([`is_alternative`]).
#[inline]
pub(crate) fn is_instant<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    (t.can_either(Capability::InstantMana, Capability::PricedMana)
        || t.can_either(Capability::SacrificeAlternative, Capability::ManaChanges)
        || t.can(Capability::RemembersMana))
        && is_priority_mana(s, t, slot, ability)
}

/// Checks the ability only in games that can offer one of these mana activations.
#[cold]
#[inline(never)]
fn is_priority_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    ability: ObjectAbility,
) -> bool {
    (t.can(Capability::InstantMana)
        && s.abilities(t, slot).any(|(a, printed)| {
            a == ability
                && (is_instant_mana(printed)
                    || is_sorcery_mana(printed)
                    || tap_x_mana(printed).is_some())
        }))
        || (t.can(Capability::ManaOutlet)
            && s.abilities(t, slot)
                .any(|(a, printed)| a == ability && is_outlet_mana(printed)))
        || is_standalone_activate(s, t, slot, ability)
}

/// Exact sources the human can activate before paying Waterbend, even when a twin
/// would make the same mana. see [CR 601.2g](https://yawgatog.com/resources/magic-rules/#R6012g):
/// "the player then has a chance to activate mana abilities".
pub(crate) fn waterbend_mana_options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let sources = unlocked(s, t, player, |_, _| true);
    add_activations::<L, false>(s, t, player, out, sources);
}

/// The candidate mana sources `player` controls, leaving out any whose mana abilities a
/// rule stops. Games whose cards stop no mana ability skip the lock check.
#[inline]
fn unlocked<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    accepts: impl Fn(L::Slot, &Derived<L>) -> bool,
) -> Bitboard<L::Slot> {
    if t.can(Capability::ManaLocks) {
        let locked = super::sources::locked(s, t, player);
        if !locked.is_empty() {
            return controlled(s, player)
                .filter(|&(slot, d)| !locked.stops(slot, d) && accepts(slot, d))
                .map(|(slot, _)| slot)
                .collect();
        }
    }
    controlled(s, player)
        .filter(|&(slot, d)| accepts(slot, d))
        .map(|(slot, _)| slot)
        .collect()
}
