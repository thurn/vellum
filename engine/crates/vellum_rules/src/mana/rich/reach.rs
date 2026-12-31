//! A bound on everything a player could pay with, found without building their sources.
//!
//! Implements: none. Answers the rich path's payability check early in `mana::rich`.

use vellum_card::mana::{HybridCounts as _, SymbolCount};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{AbilityKind, Amount, CostAction, Limit, ManaCost};
use crate::layout::Layout;
use crate::state::State;
use crate::table::{
    Capability, GameTable, counted_removal, counted_term, is_unlimited, put_counter,
    removed_counter,
};

use super::super::pool::Funds;
use super::super::remembered::Paying;
use super::super::sources::{can_tap, controlled, may_have_rich_mana};

/// Whether `cost` needs more mana than the player whose plain funds are `funds` could make
/// with every source at once: their pool and plain sources, as `funds` counts them, and the
/// most that one activation of each other permanent's mana abilities makes, as Talon Gates of
/// Madara's {1}, {T} ability makes one. Then the rich path cannot pay it either: it finds the
/// same bound after it builds every source's activations (`beyond_reach`), which costs a
/// payment check many times more. With a priced mana ability on the battlefield, most of the
/// checks the plain path fails are of spells the player cannot afford at all.
///
/// `false` where the bound is unknown: for a cost with Phyrexian symbols, which life may pay,
/// in a game with a mana-changing effect, which adds to what sources make, for a payment that
/// may spend restricted mana, which `funds` does not count, and with a mana ability whose
/// amount is counted. `exclude` is read only to check the answer in debug builds.
pub(in crate::mana) fn out_of_reach<L: Layout>(
    funds: &Funds<L>,
    s: &State<L>,
    t: &GameTable,
    cost: ManaCost<impl vellum_kernel::UnsignedNumber, impl SymbolCount>,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> bool {
    if cost.hybrid.phyrexian() > 0
        || !matches!(
            most_reachable(funds, s, t, paying, cost.total(0)),
            Reach::Most(_)
        )
    {
        return false;
    }
    // Where the sources do not fit the layout (`Full`) there is nothing to check the bound
    // against: a `Small` game whose sources outgrow it widens to `Large`, which checks it.
    debug_assert!(
        match super::super::sources::Sources::of(s, t, funds.player(), exclude, paying) {
            Ok(sources) => {
                super::pays_with_sources(s, t, funds.player(), cost, &sources) == Ok(false)
            }
            Err(_) => true,
        },
        "a cost beyond every source's reach is unpayable on the rich path"
    );
    true
}

/// What [`most_reachable`] found of the most mana a player could make with every source at once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::mana) enum Reach {
    /// Exactly this much.
    Most(u64),
    /// This much or more, where the walk stopped. An unknown amount is [`u64::MAX`].
    AtLeast(u64),
}

/// The most mana the player whose plain funds are `funds` could make with every source at once for
/// what `paying` is for, as [`out_of_reach`] bounds it. The walk of the sources stops once they make
/// `need`.
pub(in crate::mana) fn most_reachable<L: Layout>(
    funds: &Funds<L>,
    s: &State<L>,
    t: &GameTable,
    paying: Paying<L>,
    need: u64,
) -> Reach {
    if t.can(Capability::ManaChanges) || paying.reads_restrictions(t) {
        return Reach::AtLeast(u64::MAX);
    }
    let mut most = funds.units.total();
    if most >= need {
        return Reach::AtLeast(most);
    }
    let player = funds.player();
    let alternatives = t.can_either(Capability::SacrificeAlternative, Capability::PricedMana);
    // The permanents `Sources::of` would collect activations of: those the plain scan left
    // out that may have such an ability. Priced mana includes sources that untap for mana.
    for (slot, d) in controlled(s, player) {
        if !(alternatives || can_tap(s, t, player, slot, d)) || !may_have_rich_mana(s, t, slot, d) {
            continue;
        }
        let Some(made) = most_made(s, t, slot) else {
            return Reach::AtLeast(u64::MAX);
        };
        // A source `funds` counts has one unit there, its plain ability's, but may also have a
        // priced one that makes more, as Ancient Tomb's {T}, pay 2 life: Add {C}{C} does beside
        // its plain {C}. It adds what it makes beyond that unit.
        let made = if funds.has_source(slot) {
            made.saturating_sub(1)
        } else {
            made
        };
        // Each token of a stack is a permanent that activates its own ability (CR 111.1, see).
        let made = made.saturating_mul(s.multiplicity(slot));
        most = most.saturating_add(made);
        if most >= need {
            return Reach::AtLeast(most);
        }
    }
    if t.can(Capability::GraveyardMana) {
        most = most.saturating_add(super::graveyard::most_made(s, t, player));
        if most >= need {
            return Reach::AtLeast(most);
        }
    }
    if super::super::shared::possible(t) {
        most = most.saturating_add(super::repeats::shared::most_made(s, t, player));
        if most >= need {
            return Reach::AtLeast(most);
        }
    }
    if t.can(Capability::LifeOrUnlimitedMana) && super::super::paid_life::possible(t) {
        most = most.saturating_add(super::super::paid_life::most_made(s, t, player, paying));
        if most >= need {
            return Reach::AtLeast(most);
        }
    }
    Reach::Most(most)
}

/// The most mana one activation of a mana ability of the permanent in `slot` makes, with the
/// intrinsic mana ability of a basic land type making one: at least an activation's total as
/// the rich path counts it (`RichActivation::total_mana`) in a game with no mana-changing
/// effect. A mana ability without {T} whose cost removes counters from the permanent
/// ([`removed_counter`]) adds what it makes as often as they pay for it, as the rich path may
/// activate it that many times beside the permanent's other abilities, and one that takes only
/// life as often as the player has that life. One whose whole cost is mana, however often it is
/// activated, makes no more than it takes, or its amount is unknown. `None` if an ability
/// makes a counted amount.
fn most_made<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u64> {
    let mut most = u64::from(s.intrinsic_mana(t, slot) != 0);
    let mut repeated = 0u64;
    let special = t.can(Capability::LifeOrUnlimitedMana);
    for (ability, a) in s.abilities(t, slot) {
        if a.kind() != AbilityKind::Mana {
            continue;
        }
        let mut made = 0u64;
        if let Some(kind) = counted_removal(a) {
            let has = s.counters_of(slot, kind).to_u64();
            for term in a.product() {
                made = made.saturating_add(counted_term(term.amount, has));
            }
            // One without {T} is activated beside the others, once.
            if a.cost().does(CostAction::Tap) {
                most = most.max(made);
            } else {
                repeated = repeated.saturating_add(made);
            }
            continue;
        }
        for term in a.product() {
            let Amount::Fixed(n) = term.amount else {
                return None;
            };
            made = made.saturating_add(u64::from(n));
        }
        if special && is_unlimited(a) {
            repeated = repeated.saturating_add(most_unlimited(s, t, slot, a, made)?);
            continue;
        }
        match removed_counter(a) {
            Some(removed) if !a.cost().does(CostAction::Tap) => {
                let n = super::repeats::counter_repeats(
                    s,
                    t,
                    slot,
                    (ability, s.activation_limit(t, ability, a)),
                    removed,
                );
                repeated = repeated.saturating_add(made.saturating_mul(n));
            }
            // One activated up to three times each turn, or that puts counters with a limit,
            // leaves the others too.
            _ if !a.cost().does(CostAction::Tap)
                && (a.limit() == Limit::ThriceEachTurn
                    || put_counter(a).is_some_and(|(kind, _)| {
                        !crate::continuous::rule_change::permanent_cant_get_counters(
                            s, t, slot, kind,
                        )
                    })) =>
            {
                let limit = s.activation_limit(t, ability, a);
                let left = super::super::limits::uses_left(s, t, slot, ability, limit);
                repeated = repeated.saturating_add(made.saturating_mul(left));
            }
            _ => most = most.max(made),
        }
    }
    Some(most.saturating_add(repeated))
}

/// The most mana the unlimited ability `a` of the permanent in `slot`, which makes `made` each
/// time, adds beyond the mana it takes: none where it exchanges mana, and for one that takes only
/// life, what it makes as often as its controller has the life. `None` where another effect has
/// lowered its price below what it makes.
#[cold]
#[inline(never)]
fn most_unlimited<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    a: &crate::card::Ability,
    made: u64,
) -> Option<u64> {
    let player = s.controller(slot);
    if !a.cost().mana.is_zero() {
        let price = crate::continuous::ability_cost::reduced_mana(s, t, player, slot, a);
        return (made <= price.total(0)).then_some(0);
    }
    let life = s.player(player).life().to_i64().max(0).unsigned_abs();
    let each = u64::from(super::super::toll::Toll::of(s, t, slot, a).life);
    Some(made.saturating_mul(life / each.max(1)))
}
