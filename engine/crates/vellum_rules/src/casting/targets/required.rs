//! Targets that a player must choose if able ([CR 601.2c]): "If any effects say that an object or
//! player must be chosen as a target, the player chooses targets so that they obey the maximum
//! possible number of such effects without violating any rules or effects that say that an object
//! or player can't be chosen as a target."
//!
//! [`Governed::MustTarget`] asks for one such target among all of those announced, so a target is
//! left free while a later one can still be what it asks for, and the last that can is not.
//!
//! Implements: none. The rule on choosing targets belongs to the casting module.
//!
//! [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c

use vellum_card::{Governed, Objects, SpecIx, TargetSpec};
use vellum_kernel::UnsignedNumber as _;
use vellum_kernel::rule_changes::RuleKind;

use super::{Itself, TargetSet, entry_candidates, paid, restricted, target_options};
use crate::bitboard::Bitboard;
use crate::casting::steps::{chosen_for_player, target_spec, top};
use crate::casting::{divide, replicate};
use crate::continuous::rule_change;
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::state::{CastKind, CastStep, Casting, State, Zone};
use crate::table::GameTable;

/// Whether a card of the game requires targets: the one test of a game with none.
#[inline]
pub(in crate::casting) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::MustTarget).is_empty()
}

/// Leaves in `set`, what `c` may choose for its next target, only what still lets the whole
/// announcement have a target that each rule in force asks for. A rule that no choice can obey
/// leaves the set as it is: "if able".
#[cold]
#[inline(never)]
pub(super) fn narrow<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    set: &mut TargetSet<L>,
) -> Result<(), Full> {
    for among in unmet(s, t, c) {
        let mut left = *set;
        for target in set.targets(s, c.spec) {
            let slot = target.as_object().map(|object| object.slot);
            if slot.is_some_and(|slot| among.contains(slot)) {
                continue;
            }
            let mut ahead = s.clone();
            let target = slot.map_or(target, |slot| chosen_for_player(s, t, c, target, slot));
            ahead.announce_target(target)?;
            if !can_hold(&ahead, t, after_one(c), among)? {
                left.remove(target);
            }
        }
        if !(left.objects.is_empty() && left.players.is_empty() && left.abilities == 0) {
            *set = left;
        }
    }
    Ok(())
}

/// Leaves in `numbers`, the numbers of targets that may be chosen for the spec `c` is at, only those
/// with which the whole announcement can have a target that each rule in force asks for. None is no
/// answer where only this spec can have one, and neither is a number that no such target fits, as
/// two are where the targets have a total mana value of 2 or less and the only one has 2. A rule
/// that no number can obey leaves them as they are.
#[cold]
#[inline(never)]
pub(in crate::casting) fn narrow_numbers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    numbers: &mut Vec<u8>,
) -> Result<(), Full> {
    for among in unmet(s, t, c) {
        let mut left = Vec::new();
        for &number in numbers.iter() {
            let ahead = if number == 0 {
                at_spec(c, c.spec.next())
            } else {
                Casting {
                    step: CastStep::Target { left: number },
                    ..*c
                }
            };
            if can_hold(s, t, ahead, among)? {
                left.push(number);
            }
        }
        if !left.is_empty() {
            *numbers = left;
        }
    }
    Ok(())
}

/// For each rule in force that asks the player choosing for a target ([`Governed::MustTarget`]) and
/// that none of the targets chosen so far obeys, the permanents it accepts. None where the rule
/// isn't about the choice: a triggered ability's targets, and those that a player chooses for a
/// spell another player controls.
fn unmet<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> Vec<Bitboard<L::Slot>> {
    let entry = top(s);
    let mut found = Vec::new();
    if matches!(c.kind, CastKind::Trigger) || c.player != entry.controller() {
        return found;
    }
    for (maker, id, controller) in rule_change::makers(s, t, RuleKind::MustTarget) {
        let rule = t.rule(id);
        let Governed::MustTarget(Objects::All { filter, .. }) = rule.what else {
            unreachable!("a rule about what must be targeted");
        };
        if !filter::is_for(&rule.players, c.player, controller) {
            continue;
        }
        let words = s.words_of(maker);
        let among = (s.in_zone(Zone::Battlefield))
            .filter(|slot| filter.matches(s, t, slot, controller, &words));
        let met = (entry.targets.iter())
            .filter_map(|target| target.as_object())
            .any(|object| among.contains(object.slot));
        if !met && !among.is_empty() && !found.contains(&among) {
            found.push(among);
        }
    }
    found
}

/// `c`, which is choosing a target, once it has chosen one.
fn after_one<L: Layout>(c: &Casting<L>) -> Casting<L> {
    let CastStep::Target { left } = c.step else {
        unreachable!("a target is being chosen");
    };
    if left > 1 {
        Casting {
            step: CastStep::Target { left: left - 1 },
            ..*c
        }
    } else {
        at_spec(c, c.spec.next())
    }
}

/// `c` at the start of its target spec `spec`.
fn at_spec<L: Layout>(c: &Casting<L>, spec: SpecIx) -> Casting<L> {
    Casting {
        spec,
        step: CastStep::TargetCount,
        ..*c
    }
}

/// Whether one of the targets still to choose from `c` on can be one of `among`. A target that does
/// not limit a later one is passed over. For one that does, such as the player of "target creature
/// that player controls", each choice is tried in turn.
fn can_hold<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut c: Casting<L>,
    among: Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let entry = top(s);
    let Some(last) = last_accepting(s, t, c.spec, among) else {
        return Ok(false);
    };
    while c.spec.index() <= last.index() {
        let Some(spec) = target_spec(s, t, entry, c.spec) else {
            return Ok(false);
        };
        // "Up to" may still be none, so the later targets may be all there are.
        let may_be_none = c.step == CastStep::TargetCount && spec.optional && spec.minimum == 0;
        let left = still_to_choose(s, t, &c, spec)?;
        c.step = CastStep::Target { left };
        if left > 0 && chosen_by_controller(spec) {
            let options = target_options(s, t, &c);
            if !(options.objects & among).is_empty() {
                return Ok(true);
            }
            if limits_a_later(s, t, c.spec) {
                for target in options.targets(s, c.spec) {
                    let mut ahead = s.clone();
                    let slot = target.as_object().map(|object| object.slot);
                    let target =
                        slot.map_or(target, |slot| chosen_for_player(s, t, &c, target, slot));
                    ahead.announce_target(target)?;
                    if can_hold(&ahead, t, at_spec(&c, c.spec.next()), among)? {
                        return Ok(true);
                    }
                }
                if !may_be_none {
                    return Ok(false);
                }
            }
        }
        c = at_spec(&c, c.spec.next());
    }
    Ok(false)
}

/// How many targets `c` may still choose for `spec`, the one it is at, before it is known which.
fn still_to_choose<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    spec: &TargetSpec,
) -> Result<u8, Full> {
    let entry = top(s);
    if let CastStep::Target { left } = c.step {
        return Ok(left);
    }
    if !paid::applies(s, t, spec, || Itself::top(entry)) {
        return Ok(0);
    }
    if let Some(kicked) = replicate::kicked_targets(spec, c.replicates.to_u64()) {
        return Ok(kicked);
    }
    if spec.optional {
        return divide::up_to(s, t, entry, spec);
    }
    let x = entry.x.to_u8_saturating();
    Ok(restricted::fixed(s, spec, entry.controller(), x))
}

/// The last target spec of the entry on top of the stack, from `from` on, that one of `among` could
/// be chosen for, whatever the other targets are.
fn last_accepting<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    from: SpecIx,
    among: Bitboard<L::Slot>,
) -> Option<SpecIx> {
    let entry = top(s);
    let mut last = None;
    let mut ix = from;
    while let Some(spec) = target_spec(s, t, entry, ix) {
        if chosen_by_controller(spec) {
            let candidates = entry_candidates(s, t, entry, spec, Itself::top(entry));
            if !(candidates.objects & among).is_empty() {
                last = Some(ix);
            }
        }
        ix = ix.next();
    }
    last
}

/// Whether the controller of the spell or ability chooses this target, rather than an opponent or
/// chance.
fn chosen_by_controller(spec: &TargetSpec) -> bool {
    !spec.random && spec.chosen_by_opponent.is_none()
}

/// Whether what is chosen for the spec at `of` says what a later spec may choose.
fn limits_a_later<L: Layout>(s: &State<L>, t: &GameTable, of: SpecIx) -> bool {
    let entry = top(s);
    let mut ix = of.next();
    while let Some(spec) = target_spec(s, t, entry, ix) {
        if spec.follows().is_some()
            || spec.owned_by_target.is_some()
            || spec.attached_to_target.is_some()
            || spec.controlled_by_opponent_of_target.is_some()
        {
            return true;
        }
        ix = ix.next();
    }
    false
}
