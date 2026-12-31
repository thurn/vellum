//! What a creature can block and which creatures must block one attacker, as the rule changes about
//! them say (see [CR 509.1b], see [CR 509.1c]).
//!
//! [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
//! [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
//!
//! Implements: none. Reads combat rule changes for the declaration of blockers.

use vellum_card::{Governed, Objects, Types, Words};
use vellum_kernel::Number as _;

use super::{any_rule_in_force, attached_makers, combat_requirement_count};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Whether each blocking restriction on `blocker` allows it to block `attacker`
/// (see [CR 509.1b]): "If any restrictions are being disobeyed, the declaration of
/// blockers is illegal." Each rule's filter is read against the attacker's current
/// characteristics, for the controller and with the words of the permanent whose static ability
/// makes the rule: the blocker, or each Aura or Equipment attached to it (see CR 109.5). A rule that
/// a resolved effect started on the blocker is read for the controller of that effect, whom each
/// such effect keeps ([`Continuous::RuleBy`](crate::state::Continuous::RuleBy)), and the card table
/// accepts no filter that uses words in one.
///
/// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
#[cold]
#[inline(never)]
pub(crate) fn blocks_only_allows<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    blocker: L::Slot,
    attacker: L::Slot,
) -> bool {
    let of_kind = t.rules_of(RuleKind::BlocksOnly);
    if of_kind.is_empty() {
        return true;
    }
    !any_rule_in_force(s, t, blocker, of_kind, &mut |id, (_, you), words| {
        let Governed::BlocksOnly {
            blockers,
            attackers,
        } = t.rule(id).what
        else {
            unreachable!("a rule restricting a blocker's attackers");
        };
        if *attackers == vellum_card::Filter::NO_STRONGER_THAN_THIS {
            return s.power(t, attacker) > s.power(t, blocker);
        }
        // Compared with the blocker's toughness now. Damage doesn't lower it (see CR 120.6).
        if *attackers == vellum_card::Filter::WEAKER_THAN_BLOCKERS_TOUGHNESS {
            return s.power(t, attacker).to_i64() >= s.toughness(t, blocker).to_i64();
        }
        if blockers == Objects::AttachedTo {
            return !attached_makers(s, t, blocker, id).all(|maker| {
                attackers.matches(s, t, attacker, s.controller(maker), &s.words_of(maker))
            });
        }
        if !matches!(blockers, Objects::This | Objects::All { .. }) {
            return (s.object_rule_numbers(s.object_ref(blocker), Rules::NONE.with(id)))
                .filter_map(|seat| Seat::ALL.get(usize::try_from(seat).ok()?).copied())
                .any(|you| !attackers.matches(s, t, attacker, you, words));
        }
        !attackers.matches(s, t, attacker, you, words)
    })
}

/// Each requirement on this attacker names a set of possible blockers. See CR 509.1c:
/// "The defending player checks each creature they control to see whether it's affected
/// by any requirements". The declaration decides which of these creatures can actually block.
#[cold]
pub(crate) fn required_blockers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    defenders: PlayerSet,
    rules: Rules,
) -> Vec<Bitboard<L::Slot>> {
    let mut sets = Vec::new();
    for id in rules.common(t.rules_of(RuleKind::RequireBlock)).iter() {
        let Governed::RequireBlock {
            attackers,
            blockers: &Objects::All { filter, .. },
        } = t.rule(id).what
        else {
            unreachable!("only a battlefield filter is registered");
        };
        let mut add = |maker| {
            let candidates = s.permanents().slots().filter(|slot| {
                defenders.contains(s.controller(slot))
                    && s.derived(slot).types.contains(Types::CREATURE)
                    && filter.matches(s, t, slot, s.controller(maker), &s.words_of(maker))
            });
            if !candidates.is_empty() {
                sets.push(candidates);
            }
        };
        if attackers == Objects::AttachedTo {
            attached_makers(s, t, attacker, id).for_each(add);
        } else {
            add(attacker);
        }
    }
    sets
}

/// The creatures of `defenders` that must each block `attacker` if able, one entry for each
/// requirement ([`Governed::MustBlockBy`], see [CR 509.1c]): "The defending player checks each
/// creature they control to see whether it's affected by any requirements (effects that say a
/// creature must block, or that it must block if some condition is met)." `rules` are the combat
/// rules about the attacker. The filter is read now, for the controller of the permanent that says it
/// and through the words of its text, or for the player whose effect said it of this attacker. The declaration decides which of these creatures can block.
///
/// [CR 509.1c]: https://yawgatog.com/resources/magic-rules/#R5091c
#[cold]
#[inline(never)]
pub(crate) fn required_by_filter<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    defenders: PlayerSet,
    rules: Rules,
) -> Vec<L::Slot> {
    let mut required = Vec::new();
    for id in rules.common(t.rules_of(RuleKind::MustBlockBy)).iter() {
        let Governed::MustBlockBy {
            attackers,
            blockers,
        } = t.rule(id).what
        else {
            unreachable!("the one rule change of its kind");
        };
        let mut add = |you: Seat, words: Words, times: usize| {
            for (slot, d) in s.permanents_with_derived() {
                if defenders.contains(d.controller)
                    && d.types.contains(Types::CREATURE)
                    && blockers.matches(s, t, slot, you, &words)
                {
                    required.extend(std::iter::repeat_n(slot, times));
                }
            }
        };
        if attackers == Objects::AttachedTo {
            for maker in attached_makers(s, t, attacker, id) {
                add(s.controller(maker), s.words_of(maker), 1);
            }
        } else if let Objects::TriggeredOn | Objects::Target(_) = attackers {
            // Each effect that said so of this attacker kept who controlled it.
            for seat in s.object_rule_numbers(s.object_ref(attacker), Rules::NONE.with(id)) {
                if let Some(&you) = usize::try_from(seat).ok().and_then(|at| Seat::ALL.get(at)) {
                    add(you, Words::NONE, 1);
                }
            }
        } else {
            let times = combat_requirement_count(s, t, attacker, Rules::NONE.with(id));
            add(s.controller(attacker), s.words_of(attacker), times);
        }
    }
    required
}
