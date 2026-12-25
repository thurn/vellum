//! Whether an ability whose cost takes objects of total mana value X
//! ([`Measure::TotalManaValueX`](vellum_card::Measure::TotalManaValueX)) can be activated.
//!
//! Implements: none. Reads the parts, the mana and the targets for the parent module.

use crate::card::{Ability, ObjectAbility};
use crate::continuous::rule_change::CastProbe;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};

use super::super::super::parts;
use super::super::super::targets::{Itself, x::XTargets};
use super::super::{Failure, Situation};
use super::{activation_payable, has_targets};

/// Why `a`, the `ability` of the object in `slot`, can't be activated: no X that some of the
/// objects come to exactly leaves its mana payable and each of its targets something to choose.
/// X is announced before the targets (see CR 601.2b), and only a total of the objects may be
/// announced, so each total is asked about in turn.
#[cold]
#[inline(never)]
pub(super) fn failure<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    ability: ObjectAbility,
    a: &Ability,
) -> Option<Failure> {
    let player = now.player;
    let words = s.ability_words(t, slot, ability);
    let (action, chosen) = a.cost().exactly_x()?;
    let able = parts::candidates_through(s, t, player, slot, action, chosen, words);
    let by_x = (TARGETS && t.can(Capability::XTargets))
        .then(|| {
            let source = Some(s.object_ref(slot));
            XTargets::of_ability(s, t, a, player, Itself::default(), source, words)
        })
        .flatten();
    if TARGETS && by_x.is_none() {
        let aimed = match a.modes() {
            Some(modal) => {
                let source = s.object_ref(slot);
                super::super::costed::modes_targetable(s, t, modal, player, source, ability)
            }
            None => has_targets(s, t, now, slot, ability, a),
        };
        if !aimed {
            return Some(Failure::Target);
        }
    }
    let probe = CastProbe::new();
    let mut failure = Failure::Cost;
    for x in parts::exact_totals(s, t, able) {
        if x < u64::from(a.least_x()) {
            continue;
        }
        let aimed = (by_x.as_ref())
            .is_none_or(|targets| targets.allows(x, &probe, &mut |_| Ok(true)).unwrap_or(true));
        if !aimed {
            failure = Failure::Target;
        } else if activation_payable(s, t, now, slot, ability, a, x) {
            return None;
        } else {
            failure = Failure::Mana;
        }
    }
    Some(failure)
}
