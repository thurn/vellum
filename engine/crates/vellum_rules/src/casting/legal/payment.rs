//! Casting payability for mana abilities, substitute payments and Phyrexian life.
//!
//! Implements: none. Checks whether a spell's total cost can be paid.

use super::super::any_mana::{self, Spends};
use super::super::costs::{self, From};
use super::super::for_objects::ForObjects;
use super::super::targets::{Itself, costs as target_costs};
use super::super::{
    color_for_life, graveyard, life_for_less, owed, payment_keywords, start, target_life,
};
use super::ways::Ways;
use super::{
    Bitboard, Capability, Castings, Face, FaceIx, Funds, GameTable, Layout,
    OBJECT_PAYMENT_KEYWORDS, Seat, Situation, State, base_spell_cost, convoke, delve, mana,
    waterbend, x_range_start,
};
use crate::card::CastTerms;
use crate::card::{Keywords, ManaCost};
use crate::continuous::rule_change;
use crate::continuous::rule_change::Spelled;
use crate::continuous::spell_cost::Raise;
use crate::decision::{Opt, Refusal};
use crate::state::{RuleKind, SpendAs};
use vellum_card::ManaRestriction;
use vellum_kernel::layout::PaymentCost;

impl<L: Layout> Situation<L> {
    /// [`Situation::offered`] to a player who activates no mana ability: only unspent mana pays.
    pub(in crate::casting) fn offered_unspent(
        s: &State<L>,
        player: Seat,
        terms: CastTerms,
    ) -> Self {
        Situation {
            funds: std::cell::OnceCell::from(Ok(Funds::unspent(s, player))),
            restricted: std::cell::OnceCell::from(Some(Default::default())),
            ..Self::offered(player, terms)
        }
    }
}

/// Whether `cost` can be paid with restricted mana, objects (see CR 702.66a, see CR 702.51a),
/// or mana from abilities the ordinary source classes cannot express. `paid_life` is the life
/// already paid for other symbols of the cost.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn pays_otherwise<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    funds: &Funds<L>,
    by_symbol: ForObjects<L>,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    face_ref: &Face,
    costs: Castings,
    increase: u8,
    free: bool,
    x: u64,
    paid_life: u16,
) -> bool {
    let cost = by_symbol.by_mana(s, t, player, || mana::Paying::casting(s, t, slot, face));
    let contains_x = mana::contains_x(t, face_ref, costs, free);
    let mut paying = mana::Paying::casting(s, t, slot, face).for_costs(t, face_ref, costs, free);
    // Changed in place from here on: a payment is large to copy.
    paying.set_colorless(t, &cost);
    paying.set_caster(s, t, player);
    by_symbol.note_spending(t, &mut paying);
    // The mana that alone may pay for it, before the objects that may pay in place of mana.
    if paying.is_limited() && funds.pays_for(s, t, cost, Bitboard::EMPTY, paying) {
        return true;
    }
    let spelled = if t.can(Capability::RemembersMana) {
        Spelled::paid_for(s, t, player, slot, face_ref, (costs, false))
    } else {
        None
    };
    // Mana whose source's text has changed may name other spells: the payment reads its words.
    let worded = s.keeps_words();
    let may_pay = |r: &ManaRestriction| {
        worded
            || mana::may_pay(
                r,
                face_ref,
                spelled.as_ref(),
                contains_x,
                mana::has_colorless_symbol(&cost),
            )
    };
    if t.can(Capability::RemembersMana) && t.restrictions().iter().any(|r| may_pay(r)) {
        let Some(restricted) = now.restricted(s, t) else {
            return mana::assumed_payable();
        };
        let has_pool = !s.player(now.player).remembered_mana().is_empty();
        if (has_pool
            || restricted
                .iter()
                .any(|r| may_pay(t.restriction(r.restriction))))
            && paying.reads_restrictions(t)
            && funds.pays_restricted_with(s, t, cost, Bitboard::EMPTY, paying, restricted)
        {
            return true;
        }
    }
    if t.can(Capability::PaysWithObjects) {
        let keywords = payment_keywords::of(s, t, player, slot, face_ref);
        // The parts that tap permanents are tried beside these ([`super::super::mana_payment`]).
        let kept = Bitboard::EMPTY;
        // The spell's other parts are checked once its mana is found payable.
        let rest = convoke::Rest::NOTHING;
        if (keywords.contains(Keywords::DELVE)
            && delve::delve_pays(
                s, t, funds, player, slot, face, costs, by_symbol, paying, kept, rest,
            ))
            || convoke::part_among(keywords).is_some_and(|index| {
                convoke::convoke_pays(s, t, funds, player, index, by_symbol, paying, kept, rest)
            })
            || waterbend::card_pays(
                s,
                t,
                funds,
                player,
                slot,
                face,
                face_ref,
                costs,
                increase,
                by_symbol,
                x,
                Bitboard::EMPTY,
                paying,
            )
        {
            return true;
        }
    }
    t.can_either(Capability::PricedMana, Capability::ManaChanges) && {
        let owes = if t.can(Capability::LifeOrUnlimitedMana) {
            let for_mana = if now.for_energy {
                face_ref.cost.mana_value().into()
            } else {
                0
            };
            (owed::of_face(t, face_ref, costs, x))
                .and(mana::toll::Toll {
                    life: 0,
                    energy: for_mana,
                })
                .and_life(paid_life)
                .and_life(crate::casting::commander::life_owed(s, t, player, slot).into())
                .and_life(graveyard::life_to_begin(s, t, player, slot, face, costs, x).into())
                .and_life(now.target_life.get().into())
        } else {
            mana::toll::Toll::NONE
        };
        funds.pays_casting(s, t, cost, paying.owing_all(owes), &now.sources)
    }
}

/// Whether any mana `funds` counts pays `cost` for casting `face` with the options `costs`: never
/// where only some mana may pay for it, which [`pays_otherwise`] asks about.
#[inline]
pub(super) fn pays_plainly<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    face: &Face,
    costs: Castings,
) -> bool {
    !mana::limits_mana(s, t, face, costs) && funds.pays(s, t, cost, Bitboard::EMPTY)
}

/// Out of line: checks the non-plain payment paths (rich/remembered/priced/changed mana,
/// object-paying keywords, and Phyrexian life) only in a game with one of those capabilities.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_fallback<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    player: Seat,
    slot: L::Slot,
    face_index: FaceIx,
    face: &Face,
    costs: Castings,
    increase: u8,
    free: bool,
    x: u64,
    paid_life: u16,
) -> bool {
    ((t.can_either(Capability::RemembersMana, Capability::PricedMana)
        | t.can(Capability::ManaChanges)
        || mana::limits_mana(s, t, face, costs)
        || (t.can(Capability::PaysWithObjects)
            && (increase > 0
                || payment_keywords::of(s, t, now.player, slot, face)
                    .intersects(OBJECT_PAYMENT_KEYWORDS)
                || face.waterbends())))
        && pays_otherwise(
            s,
            t,
            now,
            funds,
            ForObjects::as_printed(cost),
            player,
            slot,
            face_index,
            face,
            costs,
            increase,
            free,
            x,
            paid_life,
        ))
        || (t.can(Capability::Phyrexian)
            // A cast with no options pays the face's own symbols, which few faces have.
            && (face.cost.phyrexian() > 0 || !costs.is_empty())
            && phyrexian_cast_symbols(
                s,
                t,
                now,
                slot,
                face_index,
                costs,
                increase,
                free,
                Some(x),
                1,
            )
            .is_some())
}

/// Whether `cost`, which its own symbols keep the player from paying, can be paid with the other
/// mana that may be spent to cast the card in `slot` ([`permitted`]).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_with_any_type<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    funds: &Funds<L>,
    printed: PaymentCost<L>,
    slot: L::Slot,
    face_index: FaceIx,
    face: &Face,
    costs: Castings,
    increase: u8,
    from: From,
    x: u64,
    paid_life: u16,
) -> bool {
    // A Phyrexian symbol paid with mana is an ordinary symbol of its color (see CR 107.4f), and
    // `phyrexian_cast_symbols` tries paying some with life.
    let printed = printed.paying_life(0);
    let once = now.once.get();
    let by_symbol = permitted(s, t, now.player, slot, face_index, from, printed, once);
    let cost = by_symbol.by_mana(s, t, now.player, || {
        mana::Paying::casting(s, t, slot, face_index)
    });
    (cost != printed || by_symbol.is_noted())
        && (pays_plainly(s, t, funds, cost, face, costs)
            || pays_otherwise(
                s,
                t,
                now,
                funds,
                by_symbol,
                now.player,
                slot,
                face_index,
                face,
                costs,
                increase,
                from.free(),
                x,
                paid_life,
            ))
}

/// `cost`, and the other mana that may be spent on its symbols where the permission `player` would cast
/// the card in `slot` under, or a rule change about such spells, says so (see CR 609.4b). A cast during
/// a resolution uses that effect's terms instead. `once` is what an effect that serves one spell would
/// add ([`super::super::one_spell`]).
#[inline]
#[allow(clippy::too_many_arguments)]
pub(in crate::casting) fn permitted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    from: From,
    cost: PaymentCost<L>,
    once: Option<Spends>,
) -> ForObjects<L> {
    if t.can_either(Capability::AnyTypeMana, Capability::CastsExiled) {
        with_permission(s, t, player, slot, face, from, cost, once)
    } else {
        ForObjects::as_printed(cost)
    }
}

/// [`permitted`] in a game whose cards let other mana be spent.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
fn with_permission<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: FaceIx,
    from: From,
    cost: PaymentCost<L>,
    once: Option<Spends>,
) -> ForObjects<L> {
    // As the spell notes it when it begins to be cast (`steps::begin_cast`).
    let (spends, standing) = match from {
        From::Resolution { any_mana: true, .. } => (SpendAs::AnyType, false),
        From::Resolution { .. } => (SpendAs::Itself, false),
        From::Priority | From::PriorityFree => start::permission(s, t, player, slot, face)
            .map_or((SpendAs::Itself, true), |p| (p.terms.spends, false)),
    };
    // The permission or a rule change, whichever allows more.
    let ruled = Spends::beginning(s, t, player, slot, face, standing);
    let spends = Spends::permitted(spends).max(ruled).or_once(once);
    ForObjects::of(s, t, player, cost, spends)
}

/// Checks a cost when a spell forbids mana payments. Delve and Phyrexian life can
/// still pay their parts (see CR 702.66a and see CR 107.4f).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_without_spending_mana<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    face: &Face,
    costs: Castings,
    cost: PaymentCost<L>,
    increase: u8,
    free: bool,
    x: u64,
) -> bool {
    delve::pays_without_mana(s, t, now.player, slot, face, costs, cost)
        || (cost.phyrexian() > 0
            && phyrexian_cast_symbols(
                s,
                t,
                now,
                slot,
                face_index,
                costs,
                increase,
                free,
                Some(x),
                1,
            )
            .is_some())
}

/// In a game whose cards have a mana ability that works in a hand (`mana::hand`), whether the
/// player can pay `cost` to cast the card in `slot`, the cast `paying`, without that card's own mana: the
/// card is on the stack before its cost is paid (see [CR 601.2a]): "a player first moves that
/// card ... from where it is to the stack." The funds found once for the decision count it, so
/// a card among them, or one a permanent could reveal for mana, is checked again without it.
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
#[cold]
#[inline(never)]
pub(super) fn pays_without_itself<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    funds: &Funds<L>,
    cost: PaymentCost<L>,
    slot: L::Slot,
    paying: mana::Paying<L>,
) -> bool {
    // The funds also count the card among those that a permanent may reveal for mana.
    let counted = funds.has_source(slot)
        || s.battlefield().iter().any(|&source| {
            s.abilities(t, source)
                .any(|(_, a)| crate::table::reveal_mana(a).is_some())
        });
    !counted || funds.pays_for(s, t, cost, Bitboard::single(slot), paying)
}

/// The least number of Phyrexian symbols (at least `start`) `now.player` must pay with 2 life
/// each to cast `slot`'s `face_index` with `costs`, the given X (or its minimum) and
/// `increase` more generic mana. Each life payment removes those Phyrexian symbols before
/// cost changes apply (see CR 107.4f).
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast, as `refused` does (see CR 709.3b)"
)]
pub(super) fn phyrexian_cast_symbols<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    costs: Castings,
    increase: u8,
    free: bool,
    x: Option<u64>,
    start: u8,
) -> Option<u8> {
    let player = now.player;
    let face = s.copiable(slot).turned(t, face_index).face(t);
    let x = x.unwrap_or_else(|| {
        u64::from(x_range_start(face, costs, t.keyed_grants(), free).unwrap_or(0))
    });
    let base = base_spell_cost(s, t, player, slot, face, costs, x, increase.into(), free);
    // A rule about the color of its Phyrexian symbols asks about them with the plain ones
    // ([`pays_with_life`]).
    let ruled = color_for_life::color_to_cast(s, t, player)
        .is_some_and(|color| base.phyrexian_color() == Some(color.index()));
    let max = if ruled { 0 } else { base.phyrexian() };
    if max == 0 {
        return (start == 0).then_some(0);
    }
    let no_mana = t.can(Capability::CantSpendMana) && face.cant_spend_mana();
    let funds = if no_mana {
        None
    } else {
        Some(now.funds(s, t)?)
    };
    (start..=mana::life_symbols(s, t, player, max)).find(|&life| {
        let added = now.target_life.get();
        if added > 0
            && !target_life::castable(s, t, player, slot, face, costs, added, 2 * u16::from(life))
        {
            return false;
        }
        let paid = now.apply_spell_cost(s, t, slot, face, costs, x, base.paying_life(life));
        paid.and_then(costs::fit_cost::<L>).is_ok_and(|cost| {
            if let Some(funds) = funds {
                let from = From::Priority;
                let once = now.once.get();
                let by_symbol = permitted(s, t, player, slot, face_index, from, cost, once);
                let cost = by_symbol.by_mana(s, t, player, || {
                    mana::Paying::casting(s, t, slot, face_index)
                });
                pays_plainly(s, t, funds, cost, face, costs)
                    || pays_otherwise(
                        s,
                        t,
                        now,
                        funds,
                        by_symbol,
                        player,
                        slot,
                        face_index,
                        face,
                        costs,
                        increase,
                        free,
                        x,
                        2 * u16::from(life),
                    )
            } else {
                delve::pays_without_mana(s, t, player, slot, face, costs, cost)
            }
        })
    })
}

/// Whether the spell of `face`, whose cost is `base` before spell cost changes, can be cast once some
/// number of the symbols of a color that a rule lets the player pay with life are paid so, and of
/// its Phyrexian symbols of another color, as `pays` judges what is left of the cost and the life
/// paid. The cost with every symbol paid with mana was judged already.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn pays_with_life<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    base: ManaCost<u64>,
    pays: &dyn Fn(PaymentCost<L>, u16) -> bool,
) -> bool {
    least_symbols(s, t, now, slot, face, costs, x, base, pays).is_some()
}

/// The least number of symbols that must be paid with life for [`pays_with_life`] to hold.
#[allow(clippy::too_many_arguments)]
fn least_symbols<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
    x: u64,
    base: ManaCost<u64>,
    pays: &dyn Fn(PaymentCost<L>, u16) -> bool,
) -> Option<u8> {
    let player = now.player;
    let color = color_for_life::color_to_cast(s, t, player);
    let offers = life_for_less::offers(s, t, player, slot, face);
    if color.is_none() && offers.is_empty() {
        return None;
    }
    let beside = owed::beside_cast(s, t, player, slot, face, costs, now.target_life.get());
    // Of the symbols left of `base`, once life paid for a lower cost has taken `less` of them.
    let least = |left: life_for_less::Left, less: u8| {
        let base = left.base;
        // One question covers the Phyrexian symbols of the rule's own color.
        let others = if color.is_some_and(|c| base.phyrexian_color() == Some(c.index())) {
            0
        } else {
            mana::life_symbols(s, t, player, base.phyrexian())
        };
        (0..=others)
            .filter_map(|phyrexian| {
                let paid = phyrexian.saturating_add(less);
                let beside = beside + 2 * u64::from(paid);
                if paid > 0 && !life_for_less::has_life(s, t, player, beside) {
                    return None;
                }
                let base = base.paying_life(phyrexian);
                let cost = match left.less(rule_change::Less::NONE) {
                    None => now.apply_spell_cost(s, t, slot, face, costs, x, base),
                    Some(by) => now.reduce_spell_cost(s, t, slot, face, costs, x, base, by),
                };
                let cost = cost.and_then(costs::fit_cost::<L>).ok()?;
                let Some(color) = color else {
                    return pays(cost, 2 * u16::from(paid)).then_some(paid);
                };
                let most = color_for_life::most(s, t, player, cost.symbols_of(color), beside);
                let n = (0..=most).find(|&n| {
                    let life = 2 * (u16::from(n) + u16::from(paid));
                    pays(cost.paying_life_of(color, n), life)
                })?;
                Some(n.saturating_add(paid))
            })
            .min()
    };
    let mut fewest: Option<u8> = None;
    // Every choice is tried, since a later one may take less life in all.
    let cast = (face, costs, x);
    let _ = offers.any_before_changes(
        s,
        t,
        player,
        slot,
        cast,
        base,
        &rule_change::Less::NONE,
        &mut |left, less| {
            if fewest.is_none_or(|fewest| less < fewest)
                && let Some(n) = least(left, less)
            {
                fewest = Some(fewest.map_or(n, |fewest| fewest.min(n)));
            }
            Ok(false)
        },
    );
    fewest
}

/// The least number of symbols, Phyrexian or of a color that a rule lets `now.player` pay with life,
/// they must pay with 2 life each to cast `slot`'s `face_index` with `costs`.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
#[allow(
    clippy::disallowed_methods,
    reason = "reads the face being cast, as `refused` does (see CR 709.3b)"
)]
fn least_cast_symbols<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    costs: Castings,
    increase: u8,
    free: bool,
) -> Option<u8> {
    let face = s.copiable(slot).turned(t, face_index).face(t);
    if color_for_life::color_to_cast(s, t, now.player).is_none()
        && life_for_less::offers(s, t, now.player, slot, face).is_empty()
    {
        return phyrexian_cast_symbols(s, t, now, slot, face_index, costs, increase, free, None, 0);
    }
    let grants = t.keyed_grants();
    let x = u64::from(x_range_start(face, costs, grants, free).unwrap_or(0));
    let base = base_spell_cost(
        s,
        t,
        now.player,
        slot,
        face,
        costs,
        x,
        increase.into(),
        free,
    );
    let no_mana = t.can(Capability::CantSpendMana) && face.cant_spend_mana();
    let pays = |cost: PaymentCost<L>, life: u16| {
        if no_mana {
            return delve::pays_without_mana(s, t, now.player, slot, face, costs, cost);
        }
        let cost = any_mana::left_as_paid(s, t, now.player, slot, face, cost, now.once.get());
        let from = From::Priority;
        let once = now.once.get();
        let by_symbol = permitted(s, t, now.player, slot, face_index, from, cost, once);
        let cost = by_symbol.by_mana(s, t, now.player, || {
            mana::Paying::casting(s, t, slot, face_index)
        });
        now.funds(s, t).is_some_and(|funds| {
            pays_plainly(s, t, funds, cost, face, costs)
                || pays_otherwise(
                    s, t, now, funds, by_symbol, now.player, slot, face_index, face, costs,
                    increase, free, x, life,
                )
        })
    };
    least_symbols(s, t, now, slot, face, costs, x, base, &pays)
}

/// The least life `player` must pay for Phyrexian mana symbols, or the symbols of a color that a rule
/// lets them pay with life, to take `option` with the mana they have now (see CR 107.4f). Reads only `player`'s own mana,
/// life and the card's cost, which `player` may see.
#[cold]
#[inline(never)]
pub fn phyrexian_least_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    option: Opt<L>,
) -> u8 {
    if !t.can(Capability::Phyrexian) {
        return 0;
    }
    match option {
        Opt::Cast { slot, how } => {
            let (face, costs) = how.parts();
            let ways = Ways::of(s, t, player, slot, From::Priority);
            let ways = ways.on_face(s, t, player, slot, face);
            let free = costs.is_free() || ways.free;
            let now = Situation::<L, false>::of(player);
            least_cast_symbols(s, t, &now, slot, face, costs, ways.increase, free)
                .map_or(0, |symbols| symbols.saturating_mul(2))
        }
        Opt::Activate { slot, ability } => {
            super::activation::phyrexian_activation_life(s, t, player, slot, ability)
        }
        Opt::TurnFaceUp(slot) => {
            crate::objects::face_down::least_life(s, t, player, slot).unwrap_or(0)
        }
        Opt::Unlock { slot, door } => {
            crate::objects::room::least_life(s, t, player, slot, door).unwrap_or(0)
        }
        Opt::PlotTop(slot) => crate::game::plot_top::least_life(s, t, player, slot).unwrap_or(0),
        Opt::Pass
        | Opt::PlayLand(_)
        | Opt::PlayLandFace { .. }
        | Opt::Play
        | Opt::Draw
        | Opt::Keep
        | Opt::Mulligan
        | Opt::Trigger(_)
        | Opt::Yes
        | Opt::No
        | Opt::Done
        | Opt::Attack { .. }
        | Opt::AttackAll(_)
        | Opt::Defender(_)
        | Opt::AttackPlayer(_)
        | Opt::Block(_)
        | Opt::Lethal(_)
        | Opt::Mana { .. }
        | Opt::Pool(_)
        | Opt::Number(_)
        | Opt::Plan(_)
        | Opt::Player(_)
        | Opt::Ability(_)
        | Opt::Object(_)
        | Opt::Lock { .. }
        | Opt::CancelDelayed(_)
        | Opt::EndEffect(_)
        | Opt::PayLifeForMana { .. }
        | Opt::Companion
        | Opt::ConvokeHybrid { .. }
        | Opt::FreeMulligan => 0,
    }
}

/// At the minimum X, a mana-value discount may still be unavailable (see CR 202.3e).
/// Try larger values only through the last point where a rule can lower the total cost.
#[cold]
#[inline(never)]
pub(super) fn higher_x_is_payable<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    (slot, face): (L::Slot, &Face),
    least: Option<u8>,
    can_pay: impl Fn(u64) -> bool,
) -> bool {
    let Some(least) = least else {
        return false;
    };
    // Where all the mana made has to be spent, a larger X may spend what the least one leaves.
    let from_lands = mana::plays_from_lands(s, t, now.player);
    if t.rules_of(RuleKind::SpellCost).is_empty() && !from_lands {
        return false;
    }
    let last_drop = now
        .spell_costs
        .get_or_init(|| rule_change::SpellCosts::of(s, t, now.player))
        .last_x_cost_drop(s, t, now.player, face);
    let last_drop = if from_lands && face.cost.x > 0 {
        last_drop.max(Some(u64::from(least) + mana::X_TRIED))
    } else {
        last_drop
    };
    let limited = t.can(Capability::DynamicCastLimit);
    last_drop.is_some_and(|last| {
        // Where the last drop's own X is stopped, the next one allowed has the drop too.
        let end = if limited && face.cost.x > 0 {
            rule_change::least_allowed_x(s, t, now.player, face, last)
        } else {
            last
        };
        (u64::from(least) + 1..=end).any(|x| {
            if (limited
                && rule_change::prohibits_cast_at_x(s, t, now.player, (slot, face), x, &now.probe))
                || !can_pay(x)
            {
                return false;
            }
            if std::mem::size_of::<L::Count>() == 1 && x > u64::from(u8::MAX) {
                now.probe.mark_incomplete();
            }
            true
        })
    })
}

impl<L: Layout, const TARGETS: bool> Situation<L, TARGETS> {
    /// Whether the player lacks the life the targets being tried add to the cost of casting `face`
    /// of the card in `slot` with `costs`, beside the other life it takes and the `paid` life that
    /// pays for symbols of the cost.
    #[inline]
    pub(super) fn lacks_target_life(
        &self,
        s: &State<L>,
        t: &GameTable,
        slot: L::Slot,
        face: &Face,
        costs: Castings,
        paid: u16,
    ) -> bool {
        let added = self.target_life.get();
        added > 0 && !target_life::castable(s, t, self.player, slot, face, costs, added, paid)
    }
}

/// Why the card in `slot` can't be cast as `face` with the modes `picks`, whose own costs the
/// player can pay: no legal targets of those modes leave a cost that `pays` accepts.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn modes_refused<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    face: &Face,
    costs: Castings,
    increase: u8,
    picks: vellum_card::ModePicks,
    mut pays: impl FnMut(Raise) -> bool,
) -> Option<Refusal<L>> {
    let modal = face.spell_ability_with(costs)?.modes()?;
    let itself = Itself::casting(slot, face_index, costs).costing_more(increase);
    let found = target_costs::modes_payable(
        s,
        t,
        modal,
        picks,
        face,
        now.player,
        itself,
        0,
        &mut |raise| Ok(pays(raise)),
    );
    match found {
        Ok(true) => None,
        Ok(false) => Some(Refusal::Target),
        Err(_) => {
            now.probe.mark_incomplete();
            Some(Refusal::Target)
        }
    }
}
