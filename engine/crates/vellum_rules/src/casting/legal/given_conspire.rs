//! The conspire that rule changes in force give the spells a player casts
//! ([`Governed::GrantConspire`]), as "Each red or green instant or sorcery spell you cast has
//! conspire." does: the casts that pay for it, and how many instances the spell has.
//!
//! Implements: none. The casting option defines the cost and the ability (see CR 702.78a).

use crate::card::{CastingIx, CastingOption, Castings, FaceIx, Governed, Words};
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt};
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{RuleId, RuleKind, Rules, State, Zone};
use crate::table::GameTable;

use super::super::costs::From;
use super::refusal::{leaving_hand, refused_apart};
use super::{Situation, parts};

/// Appends the cast of `face` of the card in `slot` for `costs`, which passed the checks of a cast
/// from `from` with `increase`, and then the same cast with each number of the instances of conspire
/// that rule changes give the spell. Conspire only adds a cost (see CR 702.78a), so a spell that
/// can't be cast without it can't be cast with it. One test of the table in a game with no card that
/// gives conspire.
#[inline]
#[allow(clippy::too_many_arguments)]
pub(super) fn push<L: Layout, const TARGETS: bool>(
    s: &State<L>,
    t: &GameTable,
    now: &Situation<L, TARGETS>,
    slot: L::Slot,
    face: FaceIx,
    costs: Castings,
    from: From,
    increase: u8,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    out.push(Opt::Cast { slot, face, costs })?;
    if !t.rules_of(RuleKind::GrantConspire).is_empty() {
        push_conspired(s, t, now, slot, face, costs, from, increase, out)?;
    }
    if !t.rules_of(RuleKind::GrantOffspring).is_empty() {
        super::given_offspring::push(s, t, now, slot, face, costs, from, increase, out)?;
    }
    Ok(())
}

/// [`push`]'s casts that pay for a given conspire, out of line: only a game with a card that gives
/// it comes here.
///
/// The instances are equal, so a cast names how many of them it pays for and not which. An instance
/// that the face prints is paid for before them (see [CR 702.78b]): "If a spell has multiple instances
/// of conspire, each is paid separately and triggers based on its own payment, not any other
/// instance of conspire." The printed one costs the same and can't end before the spell is cast.
///
/// A cast has room for as many as the face's own options leave ([`Castings::room`]). No printed
/// instant or sorcery lists more than two options, so there is room for two at least, and a further
/// instance is not offered.
///
/// [CR 702.78b]: https://yawgatog.com/resources/magic-rules/#R70278b
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    clippy::too_many_arguments,
    reason = "reads the face being cast (see CR 709.3b)"
)]
fn push_conspired<L: Layout, const TARGETS: bool>(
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
    let face = s.copiable(slot).turned(t, face_index).face(t);
    let prints_unpaid = (0..).zip(face.casting).any(|(index, option)| {
        matches!(option, CastingOption::Conspire) && !costs.contains(CastingIx::new(index))
    });
    if prints_unpaid {
        return Ok(());
    }
    if (s.rules_for(now.player))
        .common(t.rules_of(RuleKind::GrantConspire))
        .is_empty()
    {
        return Ok(());
    }
    // What the spell is, and the colors to share, are those of the face that is cast, which the card
    // may not have up.
    let turned = (s.object(slot).face() != face_index).then(|| s.proposed_as(slot, face_index));
    let proposed = turned.as_deref().unwrap_or(s);
    // Off the stack a split card has the colors of both halves (see CR 709.4), and the spell has
    // those of one.
    let half = if s.copiable(slot).shape(t).is_split() {
        Some(on_the_stack(s, t, slot, face_index, now.player)?)
    } else {
        None
    };
    let spell = half.as_deref().unwrap_or(proposed);
    let count = instances(spell, t, now.player, slot);
    if count == 0 {
        return Ok(());
    }
    debug_assert!(
        Castings::room(face) > 0,
        "a face that lists four options has no room for a given conspire"
    );
    for paid in 1..=count.min(Castings::room(face)) {
        let costs = costs.with_granted(face, paid);
        let refused = refused_apart(
            proposed, t, now, slot, face_index, face, costs, from, increase, true, &mut false,
        );
        let shares = || match &half {
            Some(half) => parts::spell_payable(half, t, now.player, slot, face, costs),
            None => Ok(true),
        };
        if refused.is_some() || !shares()? {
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

/// `s` with the card in `slot` on the stack as the spell `face` of `player`.
fn on_the_stack<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: FaceIx,
    player: Seat,
) -> Result<Box<State<L>>, Full> {
    let mut after = if s.object(slot).zone() == Zone::Outside {
        let mut inside = Box::new(s.clone());
        inside.admit_offered(t, slot);
        leaving_hand(&inside, t, slot)?
    } else {
        leaving_hand(s, t, slot)?
    };
    let spell = (after.spell(after.object_ref(slot))).expect("a card just put on the stack");
    after.become_spell(spell, face, player);
    Ok(after)
}

/// How many instances of conspire the rule changes in force give the spell in `slot`, which `player`
/// casts or has cast: one for each permanent or emblem that says so, and one for each other rule in
/// force, which a resolved spell or ability started. The filter reads the object in `slot` as it is in `s`, with the
/// colors that an effect gives it. The derived state must be up to date.
pub(in crate::casting) fn instances<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
) -> usize {
    let in_force = (s.rules_for(player)).common(t.rules_of(RuleKind::GrantConspire));
    if in_force.is_empty() {
        return 0;
    }
    let accepts = |&id: &RuleId| {
        let Governed::GrantConspire(spells) = t.rule(id).what else {
            unreachable!("a rule of kind GrantConspire");
        };
        spells.matches(s, t, slot, player, &Words::NONE)
    };
    let mut made = 0;
    let mut unmade = in_force;
    rule_change::each_maker(s, t, RuleKind::GrantConspire, &mut |_, id, controller| {
        if filter::is_for(&t.rule(id).players, player, controller) && accepts(&id) {
            made += 1;
            unmade = unmade.without(Rules::NONE.with(id));
        }
    });
    // A rule in force that no permanent or emblem makes is that of a resolved effect.
    made + unmade.iter().filter(accepts).count()
}
