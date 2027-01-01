//! The options at priority for the mana abilities of a player's permanents, one permanent at a time.
//!
//! Implements: none. Lists the activations that `mana::priority` offers.

use super::super::limits::used_up;
use super::super::raised::{is_counter_mana_now, is_toll_mana_now};
use super::super::remembered;
use super::super::sources::{allowed, alternative_ability, can_tap, sacrifice_without_tap, source};
use super::super::toll::can_pay_added;
use super::{
    intrinsic_now, is_mana_priced_now, is_restricted_tap, is_tap_product, needs_ability_options,
    prices_untapped,
};
use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, CostAction, ManaColor, ObjectAbility};
use crate::continuous::ability_cost::is_raised;
use crate::decision::{Candidates, OPTIONS, Opt};
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::mana::KINDS;
use crate::state::State;
use crate::table::{
    Capability, GameTable, has_dynamic_kinds, is_consumed, is_simple, is_tap_with_mana_price,
    is_untap_with_mana_price,
};

/// Whether the untapped source `player` controls in `slot` makes mana for {T} alone and also
/// has a mana ability that sacrifices it ([`alternative_ability`]): a Treasure, whose one mana
/// ability sacrifices it, has none beside it.
fn is_alternative_source<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> bool {
    source(s, t, player, slot, s.derived(slot)).is_some_and(|(.., consumed)| {
        !consumed || remembered::restricted_beside_sacrifice(s, t, slot)
    }) && alternative_ability(s, t, slot).is_some()
}

/// The kinds of mana that the ordinary mana abilities of the permanent in `slot` make, those
/// whose whole cost is {T}, where [`source`] finds nothing because another of its abilities is
/// planned in sequence. A payment made while a spell is cast or resolves takes them as
/// [`Opt::Mana`], since it applies no ability named by its index as priority does.
#[cold]
#[inline(never)]
fn ordinary_kinds<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, slot: L::Slot) -> u8 {
    let d = s.derived(slot);
    if !can_tap(s, t, player, slot, d) || !can_pay_added(s, t, player, slot) {
        return 0;
    }
    let intrinsic = intrinsic_now(s, t, player, slot, d);
    s.abilities(t, slot).fold(intrinsic, |kinds, (ability, a)| {
        let may = is_simple(a)
            && a.condition().is_none()
            && !is_raised(s, t, player, slot, a)
            && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability))
            && !used_up(s, t, slot, ability, a);
        if may {
            kinds | a.produces().colors
        } else {
            kinds
        }
    })
}

/// The mana ability of the untapped permanent in `slot` that taps and sacrifices it, as a Treasure's
/// does, for one that [`source`] finds nothing for because another of its abilities is planned in
/// sequence ([`needs_ability_options`]), as in a creature that is a Treasure and was given "{T}: Add one
/// mana of any of this creature's colors. Activate only if ...", or because an effect changes what a
/// tap of it makes, as "whenever a player taps a land for mana" does.
#[cold]
#[inline(never)]
pub(super) fn tapped_sacrifice<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> Option<ObjectAbility> {
    if !can_tap(s, t, player, slot, s.derived(slot)) {
        return None;
    }
    s.abilities(t, slot).find_map(|(ability, a)| {
        (is_consumed(a)
            && a.cost().does(CostAction::Tap)
            && !a.timing().needs_priority()
            && a.produces().colors != 0
            && !is_raised(s, t, player, slot, a)
            && allowed(s, t, slot, a, player, || s.ability_words(t, slot, ability)))
        .then_some(ability)
    })
}

pub(super) fn add_activations<L: Layout, const AT_PRIORITY: bool>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
    sources: Bitboard<L::Slot>,
) {
    let remembers = t.can(Capability::RemembersMana);
    let alternatives = t.can(Capability::SacrificeAlternative);
    let mana_changes = t.can(Capability::ManaChanges) && s.has_mana_changes();
    let priced = t.can(Capability::PricedMana);
    let rich = priced || t.can(Capability::ManaChanges);
    let kept_restricted = |slot| remembered::restricted_beside_sacrifice(s, t, slot);
    let funds = std::cell::OnceCell::new();
    // Tapping ahead is optional, so a full list keeps the options it already holds.
    let _full = Candidates::<L>::extend_options(out, sources, |out, slot| {
        let d = s.derived(slot);
        // Its restricted mana too: the mana remembers what it may be spent on.
        let restricted = || remembered::restricted_kinds(s, t, player, slot, d);
        let more = if remembers { restricted() } else { 0 };
        let individual = AT_PRIORITY && rich && needs_ability_options(s, t, slot);
        let plain = source(s, t, player, slot, d);
        // A Treasure that also taps for restricted mana is sacrificed by an option of its own, below.
        let named = plain.filter(|&(.., consumed)| !consumed || !kept_restricted(slot));
        let plain_kinds = named.map_or(0, |(kinds, ..)| kinds);
        // Offer a restricted tap ability by index when an unrestricted one shares its color.
        let overlap = if AT_PRIORITY && remembers {
            plain_kinds & more
        } else {
            0
        };
        let kinds = if individual {
            intrinsic_now(s, t, player, slot, d)
                | named
                    .filter(|&(.., consumed)| consumed)
                    .map_or(0, |(kinds, ..)| kinds)
        } else {
            named.map_or_else(
                || {
                    if mana_changes {
                        super::super::changes::standalone_kinds(s, t, player, slot, d)
                    } else {
                        0
                    }
                },
                |(kinds, ..)| kinds,
            )
        } | more
            | if !AT_PRIORITY && rich && plain.is_none() && needs_ability_options(s, t, slot) {
                ordinary_kinds(s, t, player, slot)
            } else {
                0
            };
        if kinds != 0 {
            for kind in (0..KINDS).filter(|&k| kinds & (1 << k) != 0) {
                let option = Opt::Mana {
                    slot,
                    color: ManaColor::ALL[kind],
                };
                out.push(option)?;
            }
        }
        if t.can(Capability::ActivationTax) {
            super::super::raised::options(s, t, player, slot, &funds, out)?;
        }
        if (rich || overlap != 0) && can_tap(s, t, player, slot, d) {
            for (ability, a) in s.abilities(t, slot) {
                if a.kind() != AbilityKind::Mana {
                    continue;
                }
                let words = s.ability_words(t, slot, ability);
                let raised = is_raised(s, t, player, slot, a);
                let tap_product = (is_tap_product(a, individual)
                    || (overlap != 0 && is_restricted_tap(a, overlap)))
                    && !raised
                    && can_pay_added(s, t, player, slot)
                    && allowed(s, t, slot, a, player, || words)
                    && !used_up(s, t, slot, ability, a)
                    && (AT_PRIORITY
                        || !has_dynamic_kinds(a)
                        || super::super::changes::dynamic_kinds(s, t, slot, a, &words) == 0);
                if tap_product
                    || (priced
                        && !raised
                        && is_tap_with_mana_price(a)
                        && !used_up(s, t, slot, ability, a)
                        && is_mana_priced_now(s, t, player, slot, ability, a, &words, &funds))
                {
                    out.push(Opt::Activate { slot, ability })?;
                }
            }
        }
        // A mana ability whose cost takes life or energy, removes a counter, untaps its source or is mana
        // with no {T}, which need not tap its source.
        if priced {
            let untap = super::super::sources::can_untap(s, t, player, slot, d);
            for (ability, a) in s.abilities(t, slot) {
                if is_raised(s, t, player, slot, a) {
                    continue;
                }
                if is_counter_mana_now(s, t, player, slot, ability, a)
                    || is_toll_mana_now(s, t, player, slot, ability, a)
                    || (((untap && is_untap_with_mana_price(a)) || prices_untapped(a))
                        && !used_up(s, t, slot, ability, a)
                        && is_mana_priced_now(
                            s,
                            t,
                            player,
                            slot,
                            ability,
                            a,
                            &s.ability_words(t, slot, ability),
                            &funds,
                        ))
                {
                    out.push(Opt::Activate { slot, ability })?;
                }
            }
        }
        // A fixed sacrifice ability is still available when mana changes or another
        // ability route this source away from the plain solver.
        if alternatives
            && plain.is_none()
            && let Some((ability, _)) = sacrifice_without_tap(s, t, player, slot)
        {
            out.push(Opt::Activate { slot, ability })?;
        }
        if alternatives
            && plain.is_none()
            && (mana_changes || needs_ability_options(s, t, slot))
            && let Some(ability) = tapped_sacrifice(s, t, player, slot)
        {
            out.push(Opt::Activate { slot, ability })?;
        }
        // A source's mana ability that sacrifices it, beside the ones above
        // ([`sacrifice_alternative`]): an option of its own, as each kind above activates
        // another.
        if alternatives && is_alternative_source(s, t, player, slot) {
            let ability = alternative_ability(s, t, slot).expect("a source's alternative");
            out.push(Opt::Activate { slot, ability })?;
        }
        Ok(())
    });
}
