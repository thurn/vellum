//! The offspring that rule changes in force give the spells a player casts
//! ([`Governed::GrantOffspring`]), as "Creature spells you cast gain offspring {2} as you cast
//! them." does: the casts that pay for it, and how many instances the spell has.
//!
//! Implements: none. The casting option defines the cost and the ability (see CR 702.175a–b).

use crate::card::{AddedKeyword, CastingIx, CastingOption, Castings, FaceIx, Governed, Words};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt};
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{RuleId, RuleKind, Rules, State};
use crate::table::GameTable;

use super::super::costs::From;
use super::Situation;
use super::refusal::refused_apart;

/// Appends the casts of `face_index` of the card in `slot` for `costs` that also pay one or more
/// instances of offspring granted by rule changes in force ([`Governed::GrantOffspring`]).
///
/// Offspring only adds an optional mana cost (see [CR 702.175a]), so a spell that can't be cast
/// without it can't be cast with it. Each instance is paid separately and triggers based on its
/// own payment (see [CR 702.175b]). When the face already prints an unpaid offspring of the same
/// cost, the printed one is paid before the granted ones so identical choices are not duplicated;
/// when the printed cost differs, the granted instances are offered on their own as well.
///
/// [CR 702.175a]: https://yawgatog.com/resources/magic-rules/#R702175a
/// [CR 702.175b]: https://yawgatog.com/resources/magic-rules/#R702175b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face being cast (see CR 601.2b)"
)]
pub(super) fn push<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face_index: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if (s.rules_for(now.player))
        .common(t.rules_of(RuleKind::GrantOffspring))
        .is_empty()
    {
        return Ok(());
    }
    let Some(granted_cost) = t.keyed_grants().offspring() else {
        return Ok(());
    };
    let face = s.copiable(slot).turned(t, face_index).face(t);
    if face.is_instant_or_sorcery() {
        return Ok(());
    }
    let prints_unpaid_same = (0..).zip(face.casting).any(|(index, option)| {
        matches!(option, CastingOption::Offspring(cost) if *cost == granted_cost)
            && !costs.contains(CastingIx::new(index))
    });
    if prints_unpaid_same {
        return Ok(());
    }
    let turned = (s.object(slot).face() != face_index).then(|| s.proposed_as(slot, face_index));
    let proposed = turned.as_deref().unwrap_or(s);
    let count = instances(proposed, t, now.player, slot);
    if count == 0 {
        return Ok(());
    }
    let keyword = AddedKeyword::Offspring(granted_cost);
    for paid in 1..=count {
        let Some(costs) = (t.keyed_grants()).with_keyword(costs, face, keyword, paid) else {
            break;
        };
        let refused = refused_apart(
            proposed, t, now, slot, face_index, face, costs, from, increase, true, &mut false,
        );
        if refused.is_some() {
            break;
        }
        out.push(Opt::Cast {
            slot,
            face: face_index,
            costs,
        })?;
    }
    Ok(())
}

/// How many instances of offspring the rule changes in force give the spell in `slot`, which
/// `player` casts: one for each permanent or emblem that says so, and one for each other rule in
/// force. The derived state must be up to date.
pub(in crate::casting) fn instances<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> usize {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::GrantOffspring));
    if in_force.is_empty() {
        return 0;
    }
    let accepts = |&id: &RuleId, words: &Words| {
        let Governed::GrantOffspring { spells, .. } = t.rule(id).what else {
            unreachable!("a rule of kind GrantOffspring");
        };
        spells.matches(s, t, slot, player, words)
    };
    let mut made = 0;
    let mut unmade = in_force;
    rule_change::each_maker(
        s,
        t,
        RuleKind::GrantOffspring,
        &mut |maker, id, controller| {
            if !filter::is_for(&t.rule(id).players, player, controller) {
                return;
            }
            unmade = unmade.without(Rules::NONE.with(id));
            let words = maker.map_or(Words::NONE, |maker| s.words_of(maker));
            if accepts(&id, &words) {
                made += 1;
            }
        },
    );
    made + unmade.iter().filter(|id| accepts(id, &Words::NONE)).count()
}
