//! Whom a creature can't attack because a permanent, or the creature itself, says so (see
//! [CR 508.1c]).
//!
//! [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
//!
//! Implements: none. Reads combat rule changes for the declaration of attackers.

use vellum_card::{ChosenKind, Governed, Objects};

use super::super::rule_change::{
    maker_of, object_rules, own_condition_holds, own_condition_holds_against,
};
use crate::filter::Evaluate as _;
use crate::layout::Layout;
use crate::state::{Rules, State};
use crate::table::GameTable;
use vellum_kernel::chosen::ChosenValue;

/// Whom the rule changes of [`RuleKind::CantAttackYou`] keep the creature in `slot` from
/// attacking (see [CR 508.1c]).
pub(crate) struct Barring {
    /// The controllers of the permanents that say it can't attack them or their planeswalkers, and
    /// its owner, if it says that it can't attack them or theirs.
    pub(crate) with_planeswalkers: crate::PlayerSet,
    /// Those of them whose permanents say it can't attack any permanent they control.
    pub(crate) with_permanents: crate::PlayerSet,
    /// Its owner, if it says that it can't attack its owner, the players it attacked this turn,
    /// if it says that it can't attack them again, and the players of whom a permanent says that no
    /// creature can attack them.
    pub(crate) alone: crate::PlayerSet,
}

/// The players the creature in `slot` can't attack ([`Barring`]): those whose permanents' static
/// abilities make one of `of_kind`, not empty, whose condition holds, and which is about the
/// creature: its filter, read for that controller, accepts the creature, or it is about the creature
/// the permanent is attached to. Also the creature's owner, if an ability of its own says so.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
#[cold]
#[inline(never)]
pub(crate) fn players_barring<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    of_kind: Rules,
) -> Barring {
    let lost = s.any_abilities_lost();
    let mut with_planeswalkers = crate::PlayerSet::default();
    let mut with_permanents = crate::PlayerSet::default();
    let mut alone = crate::PlayerSet::default();
    for (maker, d) in s.permanents_with_derived() {
        for id in object_rules(s, t, maker).common(of_kind).iter() {
            let holds = || {
                (!lost || maker_of(s, t, maker, id).is_some())
                    && own_condition_holds(s, t, maker, id)
            };
            let what = t.rule(id).what;
            if let Governed::AttackYouOrYourPlaneswalkers(Objects::All { filter, .. }) = what {
                if holds() && filter.matches(s, t, slot, d.controller, &s.words_of(maker)) {
                    with_planeswalkers.insert(d.controller);
                }
            } else if let Governed::AttackYouOrYourPlaneswalkers(Objects::AttachedTo) = what {
                // "Enchanted creature can't attack you or planeswalkers you control": "you" is
                // whoever controls the Aura now (see [CR 109.5]).
                if s.object(maker).attached_to() == Some(slot) && holds() {
                    with_planeswalkers.insert(d.controller);
                }
            } else if let Governed::AttackYouOrYourPermanents(Objects::All { filter, .. }) = what {
                if holds() && filter.matches(s, t, slot, d.controller, &s.words_of(maker)) {
                    with_planeswalkers.insert(d.controller);
                    with_permanents.insert(d.controller);
                }
            } else if let Governed::AttackYou(Objects::All { filter, .. }) = what {
                // X is the color the permanent chose, if its filter asks for it (see
                // [CR 607.2d]): "The second ability refers only to a choice made as a result of
                // the first ability."
                let chosen = || {
                    s.chosen_of(maker, ChosenKind::Color)
                        .map_or(0, ChosenValue::x)
                };
                let words = s.words_of(maker);
                if holds() && filter.matches_x(s, t, slot, d.controller, &words, chosen()) {
                    alone.insert(d.controller);
                }
            } else if let Governed::AttackYou(Objects::AttachedTo) = what {
                // "Enchanted creature ... can't attack you": its planeswalkers stay open.
                if s.object(maker).attached_to() == Some(slot) && holds() {
                    alone.insert(d.controller);
                }
            } else if let Governed::AttackItsOwner(Objects::This) = what {
                if maker == slot
                    && holds()
                    && let Some(owner) = s.object(slot).owner()
                {
                    alone.insert(owner);
                }
            } else if let Governed::AttackItsOwnerOrPlaneswalkers(Objects::This) = what {
                if maker == slot
                    && holds()
                    && let Some(owner) = s.object(slot).owner()
                {
                    with_planeswalkers.insert(owner);
                }
            } else if matches!(what, Governed::CannotRepeatDefender) {
                // See CR 508.6: the players it was declared attacking this turn, of whom a
                // planeswalker's controller is none.
                if maker == slot && holds() {
                    alone = alone.union(s.players_attacked(slot));
                }
            } else if matches!(what, Governed::PlayerBeAttacked) {
                // "Creatures can't attack a player unless that player ...": asked of each player it
                // could attack (see CR 508.1c).
                if !lost || maker_of(s, t, maker, id).is_some() {
                    let barred = (s.defending_players())
                        .filter(|p| own_condition_holds_against(s, t, maker, id, Some(p)));
                    alone = alone.union(barred);
                }
            } else if let Governed::AttackNearest(_) = what {
                // `combat::direction` reads it for the creature's controller.
            } else {
                unreachable!("a rule change of the kind that keeps creatures from attacking you");
            }
        }
    }
    Barring {
        with_planeswalkers,
        with_permanents,
        alone,
    }
}
