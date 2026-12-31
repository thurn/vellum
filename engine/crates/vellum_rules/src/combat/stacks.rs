//! Stack-aware combat helpers for copy-on-write token stacks in [`crate::layout::Large`].
//!
//! Implements: none. Scales combat declarations and combat damage for stacked tokens.

use vellum_kernel::stacks::{MAX_MULTIPLICITY, TokenMultiplicity as _};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::shared_attack::{ask_attackers, attacking_player, of_player};
use super::unattackable::declared_targets;
use super::{class_of, declare_attacker, eligible_attackers};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// How many attackers declaring `slot` adds to [`crate::state::Count::AttackersDeclared`]:
/// its stack multiplicity in `Large`, or 1 in `Small`.
#[inline]
pub(super) fn attacker_count<L: Layout>(s: &State<L>, slot: L::Slot) -> Result<L::Count, Full> {
    if L::Multiplicity::SUPPORTED {
        L::Count::try_from_u64(s.multiplicity(slot)).ok_or(Full::here())
    } else {
        Ok(L::Count::ONE)
    }
}

/// How much damage is lethal to each token of the stack in `slot`: 1 from a source with
/// `deathtouch` (see CR 702.2c), and otherwise what is left of its toughness, but at least 1.
pub(crate) fn lethal_per_token<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    deathtouch: bool,
) -> u64 {
    if deathtouch {
        return 1;
    }
    let toughness = s.derived(slot).toughness;
    let total = crate::continuous::rule_change::lethal_total(s, t, slot, toughness);
    let left = total - s.object(slot).damage().to_i64();
    u64::try_from(left.max(1)).expect("at least 1")
}

/// Whether `attack_decision` should offer [`crate::decision::Opt::AttackAll`] for `slot`:
/// always for a stacked token (`multiplicity > 1`), or for an interchangeable class when
/// `groups` is enabled.
#[inline]
pub(super) fn offers_attack_all<L: Layout>(
    s: &State<L>,
    eligible: Bitboard<L::Slot>,
    slot: L::Slot,
    groups: bool,
) -> bool {
    (L::Multiplicity::SUPPORTED && s.multiplicity(slot) > 1)
        || (groups && class_of(s, eligible, slot).one_per_stack().several())
}

/// Applies [`crate::decision::Opt::AttackAll`] for `slot`: declares the entire stack (and any
/// interchangeable attackers when `single_target` and `group_picks` is enabled) in O(distinct
/// stacks) without splitting.
pub(super) fn attack_all<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    // What is left once a player has no room may not be what an attacker attacks until it is aimed.
    let single_target = declared_targets(s, t)?.len() == 1 && !super::crowded::possible(t);
    let stacked = L::Multiplicity::SUPPORTED && s.multiplicity(slot) > 1;
    let expand_class = single_target
        && !t.can(crate::table::Capability::CombatRequirements)
        && (!stacked || s.profile().group_picks.contains(attacking_player(s)));
    if expand_class {
        let eligible = eligible_attackers::<L, false>(s, t).collect();
        let class = class_of(s, of_player(s, eligible, attacking_player(s)), slot);
        // Declaring an attacker leaves the battlefield's order as it is.
        for i in 0..s.battlefield().len() {
            let member = s.battlefield()[i];
            if class.contains(member) {
                declare_attacker(
                    s,
                    t,
                    sink,
                    s.permanent_at(member).expect("an eligible attacker"),
                )?;
            }
        }
        ask_attackers(s, None);
    } else {
        declare_attacker(
            s,
            t,
            sink,
            s.permanent_at(slot).expect("an eligible attacker"),
        )?;
        let next = if single_target { None } else { Some(slot) };
        ask_attackers(s, next);
    }
    Ok(())
}

/// Scales a per-token damage amount by a stack's multiplicity in 64-bit safe arithmetic, capping
/// at `MAX_MULTIPLICITY / 2` so subtracting from a player's life total never underflows `i64`.
#[inline]
pub(crate) fn scale_damage<L: Layout>(per_token: L::Count, mult: u64) -> L::Count {
    if !L::Multiplicity::SUPPORTED || mult <= 1 {
        return per_token;
    }
    let cap = MAX_MULTIPLICITY / 2;
    let total = per_token.to_u64().saturating_mul(mult).min(cap);
    L::Count::try_from_u64(total).expect("capped damage fits Large::Count")
}

/// Scales a per-token lethal damage threshold by `slot`'s stack multiplicity for trample and
/// combat damage assignment (see [CR 702.19b]).
///
/// [CR 702.19b]: https://yawgatog.com/resources/magic-rules/#R70219b
#[inline]
pub(super) fn lethal_damage_scaled<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    per_token: u64,
) -> L::Count {
    if L::Multiplicity::SUPPORTED {
        let mult = s.multiplicity(slot);
        if mult > 1 {
            let total = per_token.saturating_mul(mult).min(MAX_MULTIPLICITY);
            return L::Count::try_from_u64(total).expect("capped lethal damage fits Large::Count");
        }
    }
    L::Count::try_from_u64(per_token).expect("positive toughness fits the layout's count")
}
