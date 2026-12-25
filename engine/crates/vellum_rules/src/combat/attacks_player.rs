//! Requirements to attack some players ([`Governed::AttacksPlayerIfAble`]), as encore's copies
//! have: "attacks that opponent this turn if able", or to attack any player: "attacks a player each
//! combat if able". Each is one of a creature's requirements to
//! attack ([CR 508.1d]): "If the number of requirements that are being obeyed is fewer than the
//! maximum possible number of requirements that could be obeyed without disobeying any
//! restrictions, the declaration of attackers is illegal." It is obeyed only by attacking one
//! of the players it names, so attacking a planeswalker or a battle obeys none of it.
//!
//! A static ability can make the requirement of a group of creatures too: "All creatures attack
//! enchanted creature's controller each combat if able."
//! ([`RuleKind::AttacksHostsController`]).
//!
//! Every function here is out of line and asked only in a game whose cards have a combat
//! requirement ([`crate::table::Capability::CombatRequirements`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use vellum_card::{Governed, Objects, Players};

use crate::PlayerSet;
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate as _;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{RuleKind, Rules, State};
use crate::table::GameTable;

/// Of the requirements to attack in `rules`, a creature's, how many are to attack some players
/// ([`Governed::AttacksPlayerIfAble`]), which only attacking one of those players obeys.
#[cold]
#[inline(never)]
pub(crate) fn count(t: &GameTable, rules: Rules) -> u32 {
    let mut count = 0;
    for id in rules.common(t.rules_of(RuleKind::MustAttack)).iter() {
        if matches!(t.rule(id).what, Governed::AttacksPlayerIfAble(_)) {
            count += 1;
        }
    }
    count
}

/// How many of the requirements `rules` holds for the creature in `slot` attacking `player`
/// obeys: each requirement to attack some players that names `player`, read for the
/// creature's owner as "you" ([`Governed::AttacksPlayerIfAble`]).
#[cold]
#[inline(never)]
pub(crate) fn obeyed_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    rules: Rules,
    player: Seat,
) -> u32 {
    let Some(owner) = s.object(slot).owner() else {
        return 0;
    };
    let mut obeyed = 0;
    for id in rules.common(t.rules_of(RuleKind::MustAttack)).iter() {
        let rule = t.rule(id);
        if !matches!(rule.what, Governed::AttacksPlayerIfAble(_)) {
            continue;
        }
        let obeys = if rule.players == Players::ThatPlayer {
            let object = s.object_ref(slot);
            let defending = u32::try_from(player.index()).expect("a seat index fits in u32");
            s.object_rule_numbers(object, Rules::NONE.with(id))
                .any(|seat| seat == defending)
        } else {
            named(s, rule.players, owner).contains(player)
        };
        obeyed += u32::from(obeys);
    }
    obeyed
}

/// The players `players` names for `owner` as "you". The card table accepts only "each
/// opponent" and everyone, which "attacks a player" means (`vellum_kernel`'s
/// `rule_changes::combat`).
fn named<L: Layout>(s: &State<L>, players: Players, owner: Seat) -> PlayerSet {
    if matches!(players, Players::EachOpponent) {
        s.opponents_of(owner)
    } else if matches!(players, Players::EachPlayer) {
        s.players()
    } else {
        PlayerSet::default()
    }
}

/// How many static abilities require the creature in `slot` to attack the player who controls what
/// the permanent with the ability is attached to ([`RuleKind::AttacksHostsController`]): all of
/// them, or with `player` given those that attacking that player obeys. None, after one test, in a
/// game with no card that says it. A creature of that player has the requirement and can't obey
/// it, since a player's creatures attack only the defending players (see CR 508.1b).
#[inline]
pub(crate) fn of_hosts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Option<Seat>,
) -> u32 {
    if (t.rules_of(RuleKind::AttacksHostsController)).is_empty() {
        0
    } else {
        of_hosts_in_force(s, t, slot, player)
    }
}

/// [`of_hosts`] in a game with a card that says it. The filter is read for the controller of the
/// permanent with the ability, through the words of its text.
#[cold]
#[inline(never)]
fn of_hosts_in_force<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    player: Option<Seat>,
) -> u32 {
    let mut count = 0;
    for (maker, id, you) in makers(s, t, RuleKind::AttacksHostsController) {
        let Governed::AttacksPlayerIfAble(Objects::All { filter, .. }) = t.rule(id).what else {
            continue;
        };
        let host = (s.object(maker).attached_to()).filter(|&host| s.object(host).on_battlefield());
        if let Some(host) = host
            && player.is_none_or(|player| s.controller(host) == player)
            && filter.matches(s, t, slot, you, &s.words_of(maker))
        {
            count += 1;
        }
    }
    count
}
