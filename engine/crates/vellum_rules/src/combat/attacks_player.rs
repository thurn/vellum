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
//! ([`RuleKind::AttacksHostsController`]). So can one of the creature with it: "attacks an opponent
//! with the most life among your opponents each combat if able".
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

/// The rule IDs for requirements that only attacking one of the named players obeys.
#[cold]
#[inline(never)]
pub(crate) fn aimed_rules(t: &GameTable, rules: Rules) -> Rules {
    rules
        .common(t.rules_of(RuleKind::MustAttack))
        .iter()
        .filter(|&id| matches!(t.rule(id).what, Governed::AttacksPlayerIfAble(_)))
        .fold(Rules::NONE, Rules::with)
}

/// How many of the requirements `rules` holds for the creature in `slot` attacking `player`
/// obeys: each requirement to attack some players that names `player`
/// ([`Governed::AttacksPlayerIfAble`]). "That player", "you" and a chosen player are the player the
/// effect kept as it began. The other players are read for the creature's owner.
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
    let object = s.object_ref(slot);
    for id in rules.iter() {
        let rule = t.rule(id);
        let one = Rules::NONE.with(id);
        let count = if matches!(
            rule.players,
            Players::ThatPlayer | Players::You | Players::Chosen
        ) {
            let defending = u32::try_from(player.index()).expect("a seat index fits in u32");
            s.object_rule_numbers(object, one)
                .filter(|&seat| seat == defending)
                .count()
        } else if named(s, rule.players, owner).contains(player) {
            s.effect_rule_ids_on(object)
                .filter(|&rule| rule == id)
                .count()
        } else {
            0
        };
        obeyed += u32::try_from(count).expect("fewer effects than fit in u32");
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
/// it, since a player's creatures attack only the defending players (see CR 508.1b). Those of the
/// creature itself to attack an opponent with the most life
/// ([`Governed::AttackHighestLifeOpponent`]) are counted with them.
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
        if matches!(t.rule(id).what, Governed::AttackHighestLifeOpponent) {
            let obeyed = |player| with_most_life(s, s.opponents_of(you)).contains(player);
            count += u32::from(maker == slot && player.is_none_or(obeyed));
            continue;
        }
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

/// Those of `players` whose life total none of the others exceeds: several if they are tied.
fn with_most_life<L: Layout>(s: &State<L>, players: PlayerSet) -> PlayerSet {
    let life = |player| s.player(player).life();
    players.filter(|player| !players.any(|other| life(other) > life(player)))
}
