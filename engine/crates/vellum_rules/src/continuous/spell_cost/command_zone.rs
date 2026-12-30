//! Eminence: what the cards in the command zone change of what their owners' spells cost
//! ([`vellum_card::Ability::eminence`]), found beside what emblems change.
//!
//! Each such ability works on the battlefield too, where the scan of permanents finds it. "Other"
//! is held by comparing the card with the spell: a commander being cast is on the stack (see
//! CR 601.2a), where the ability doesn't work, though its cost is also asked before it is moved.
//!
//! Implements: none. Reads the rule changes of cards in the command zone for a spell's cost.

use vellum_card::{AbilityKind, Governed, Zone};
use vellum_kernel::layout::Layout;
use vellum_kernel::rule_changes::{RuleId, Rules};

use super::changes::CostChanges;
use super::would_be_the_nth;
use crate::filter;
use crate::ids::Seat;
use crate::state::State;
use crate::table::{Capability, GameTable};

/// Calls `found` with each rule of `rules` that an ability of a card in the command zone makes for
/// `player`, and the card's slot, until it returns false. Returns whether it never did. "You" is
/// the card's owner (see [CR 108.4a]): "If anything asks for the controller of a card that doesn't
/// have one (because it's not a permanent or spell), use its owner instead."
///
/// [CR 108.4a]: https://yawgatog.com/resources/magic-rules/#R1084a
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "a card in the command zone has its printed abilities"
)]
fn each_rule<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    found: &mut dyn FnMut(RuleId, L::Slot) -> bool,
) -> bool {
    // An emblem's rules are its holder's ([`super::emblems`]), and it says no zone.
    let made = |slot: L::Slot| s.definition(slot).rules(t).common(rules);
    let makers = (s.command_zone())
        .filter(|slot| s.object(slot).owner() == Some(player) && !made(slot).is_empty());
    for slot in makers.sorted(|slot| slot) {
        for ability in t.def(s.copiable(slot).record(t).0).front().abilities {
            let (AbilityKind::Static, true, Some(rule)) = (
                ability.kind(),
                ability.zones().contains(Zone::Command),
                ability.rule(),
            ) else {
                continue;
            };
            let Some(id) = t.rule_id(rule).filter(|&id| made(slot).contains(id)) else {
                continue;
            };
            if filter::is_for(&rule.players, player, player) && would_be_the_nth(s, t, id, player) {
                crate::coverage::hit(ability);
                if !found(id, slot) {
                    return false;
                }
            }
        }
    }
    true
}

/// Adds the rules that emblems ([`super::emblems`]) and cards in the command zone make for
/// `player`, to `any` where they are for every spell and else to `active`. Returns `false` if
/// `active` overflows, so that the caller falls back to [`super::cost_changes`].
#[cold]
#[inline(never)]
pub(super) fn add_rules<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    rules: Rules,
    any: &mut CostChanges,
    active: &mut [Option<(RuleId, L::Slot)>; 8],
    len: &mut usize,
) -> bool {
    if t.can(Capability::EmblemStatics)
        && !super::emblems::add_emblem_rules(s, t, player, rules, any, active, len)
    {
        return false;
    }
    !t.can(Capability::Eminence)
        || each_rule(s, t, player, rules, &mut |id, slot| {
            let Some(place) = active.get_mut(*len) else {
                return false;
            };
            *place = Some((id, slot));
            *len += 1;
            true
        })
}

/// Adds the changes that cards in the command zone other than `spell` make for `player`, of the
/// rules in `printed`, which accept the spell in their printed words: no effect changes the words of
/// a card in the command zone.
pub(super) fn add_changes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    spell: L::Slot,
    printed: Rules,
    changes: &mut CostChanges,
) {
    each_rule(s, t, player, printed, &mut |id, slot| {
        let Governed::SpellCosts { change, .. } = t.rule(id).what else {
            unreachable!("a rule change about what a spell costs");
        };
        if slot != spell {
            changes.add(change, 0);
        }
        true
    });
}
