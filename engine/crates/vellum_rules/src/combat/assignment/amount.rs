//! How much combat damage a creature assigns, and whether a blocked creature assigns it as
//! though it weren't blocked, where a rule change says so
//! ([`vellum_card::Governed::AssignsCombatDamage`]).
//!
//! Implements: none. The combat damage module declares the rules of assigning it.

use vellum_card::{Assigns, Governed};
use vellum_kernel::Number as _;

use super::{assigner, assigns_now, freely, onto_creature};
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::continuous::combat_rules::any_rule_in_force;
use crate::continuous::rule_change::groups;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::state::{LethalAssignment, RuleKind, Rules, State};
use crate::table::GameTable;

/// The combat damage the creature in `slot` assigns ([CR 510.1a]): "Each attacking creature
/// and each blocking creature assigns combat damage equal to its power. Creatures that would
/// assign 0 or less damage this way don't assign combat damage at all." A rule change may say
/// it assigns damage equal to its toughness instead, or as though a negative power were positive, or
/// none. None wins, and then toughness (Loot, the Anomaly's ruling). One test of the
/// table in a game whose cards say neither.
///
/// [CR 510.1a]: https://yawgatog.com/resources/magic-rules/#R5101a
#[inline]
pub fn assigned<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> L::Count {
    let of_kind = t.rules_of(RuleKind::AssignsCombatDamage);
    if of_kind.is_empty() {
        return power(s, slot);
    }
    assigned_in_force(s, t, slot, of_kind)
}

#[cold]
#[inline(never)]
fn assigned_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> L::Count {
    let mut toughness = false;
    let mut positive = false;
    let nothing = any_rule_in_force(s, t, slot, of_kind, &mut |id, _, _| {
        let Governed::AssignsCombatDamage { by, .. } = t.rule(id).what else {
            unreachable!("a rule of kind `AssignsCombatDamage`");
        };
        toughness |= by == Assigns::Toughness;
        positive |= by == Assigns::PositivePower;
        by == Assigns::Nothing
    });
    if nothing {
        L::Count::ZERO
    } else if toughness {
        // Doran, the Siege Tower's ruling: a creature with toughness 0 or less assigns no
        // combat damage.
        L::Count::try_from_i64(s.derived(slot).toughness.to_i64().max(0))
            .expect("positive toughness fits the layout's count")
    } else if positive {
        L::Count::try_from_i64(s.derived(slot).power.to_i64().saturating_abs())
            .expect("the size of a power fits the layout's count")
    } else {
        power(s, slot)
    }
}

/// The creature's power as the combat damage it assigns, 0 if it is less.
fn power<L: Layout>(s: &State<L>, slot: L::Slot) -> L::Count {
    L::Count::try_from_i64(s.derived(slot).power.to_i64().max(0))
        .expect("positive power fits the layout's count")
}

/// Whether a game's combat damage steps may ask whether a blocked creature assigns its damage
/// as though it weren't blocked ([`Assigns::AsThoughUnblocked`]) or divided freely
/// ([`Assigns::DividedAmongDefendingAndCreatures`]), or have one assign it as though it weren't
/// blocked without being asked ([`Assigns::AlwaysAsThoughUnblocked`]): only a game with a card that
/// says it, whose damage steps then run where they may pause for the answer.
#[inline]
pub(crate) fn may_ask(t: &GameTable) -> bool {
    let of_kind = t.rules_of(RuleKind::AssignsCombatDamage);
    !of_kind.is_empty()
        && of_kind.iter().any(|id| {
            let what = t.rule(id).what;
            is_as_though_unblocked(what) || freely::says(what) || onto_creature::says(what)
        })
}

fn is_as_though_unblocked(what: Governed) -> bool {
    matches!(
        what,
        Governed::AssignsCombatDamage {
            by: Assigns::AsThoughUnblocked | Assigns::AlwaysAsThoughUnblocked,
            ..
        }
    )
}

/// [`is_as_though_unblocked`] of a choice made before damage, as a spell resolved.
fn is_always_as_though_unblocked(what: Governed) -> bool {
    matches!(
        what,
        Governed::AssignsCombatDamage {
            by: Assigns::AlwaysAsThoughUnblocked,
            ..
        }
    )
}

/// Asks whoever assigns the damage of each blocked attacker that assigns damage in this
/// step, and may assign it as though it weren't blocked, whether it does: "You may have this
/// creature assign its combat damage as though it weren't blocked." Rhox's rulings: all of it
/// goes to the blockers or all of it to what it attacks (see CR 510.1b), never some to each,
/// and where a creature with banding blocks it, the defending player decides ([`assigner`],
/// see CR 702.22j). The yes answers come back as an assignment of the creature to itself, which
/// the division of damage then skips and [`unblocked_by_choice`] reads. So does a creature that an
/// effect already chosen for has do it, of which nobody is asked.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<L::Queue<LethalAssignment<L>, 32>, Full> {
    let mut chosen: L::Queue<LethalAssignment<L>, 32> = Default::default();
    let of_kind = t.rules_of(RuleKind::AssignsCombatDamage);
    for &slot in s.battlefield() {
        if !s.object(slot).is_blocked() || !assigns_now(s, slot) || assigned(s, t, slot).is_zero() {
            continue;
        }
        let mut asks = false;
        let always = any_rule_in_force(s, t, slot, of_kind, &mut |id, _, _| {
            asks |= is_as_though_unblocked(t.rule(id).what);
            is_always_as_though_unblocked(t.rule(id).what)
        }) || groups::includes(s, t, slot, RuleKind::AssignsCombatDamage);
        if always {
            chosen.push(LethalAssignment {
                source: slot,
                target: slot,
            })?;
            continue;
        }
        if !asks {
            continue;
        }
        let mut options = <L::Queue<Opt<L>, OPTIONS>>::default();
        options.push(Opt::Yes)?;
        options.push(Opt::No)?;
        let d = Decision::options(
            assigner(s, t, slot),
            DecisionKind::YesNo,
            options,
            Prompt::new(Purpose::AssignAsUnblocked),
        )
        .about(Bitboard::single(slot));
        let answer = crate::replacement::answer(s, sink, &d)?;
        if d.candidates.option(answer) == Some(Opt::Yes) {
            chosen.push(LethalAssignment {
                source: slot,
                target: slot,
            })?;
        }
    }
    Ok(chosen)
}

/// Whether the attacker in `slot`'s controller chose to have it assign its combat damage as
/// though it weren't blocked ([`ask`]).
#[inline]
pub(super) fn unblocked_by_choice<L: Layout>(
    slot: L::Slot,
    lethal: &[LethalAssignment<L>],
) -> bool {
    lethal
        .iter()
        .any(|pick| pick.source == slot && pick.target == slot)
}

/// The attackers whose damage no player divides, from the answers asked before any division:
/// those [`unblocked_by_choice`] names and those [`onto_creature::ask`] put onto a creature.
pub(super) fn chosen<L: Layout>(lethal: &[LethalAssignment<L>]) -> Bitboard<L::Slot> {
    lethal.iter().map(|pick| pick.source).collect()
}
