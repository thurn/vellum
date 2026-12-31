//! Combat against more than one defending player: what each attacker may attack, and the
//! declaration of blockers by each defending player in turn.
//!
//! A game of two has one defending player. There every function here answers as the
//! declaration did before games seated more than two: the one attack option for the player is
//! [`Opt::Defender`]`(None)`, and the one defending player declares blockers with
//! `done` empty in [`Pending::DeclareBlockers`], so its decisions and state hashes are
//! unchanged.
//!
//! Implements: CR 802.3, CR 802.4

use vellum_card::Governed;

#[cfg(doc)]
use super::block_team;
use super::shared_attack::attacking_player;
use crate::PlayerSet;
use crate::continuous::rule_change::makers;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, Pending, RuleKind, State};
use crate::table::GameTable;

/// The attack option for each defending player of a game with more than one, in turn order
/// from the active player, pushed onto `list` ([CR 802.3]): "As the attacking player declares
/// each attacking creature, they choose a defending player, a planeswalker controlled by a
/// defending player, or a battle protected by a defending player for it to attack."
///
/// [CR 802.3]: https://yawgatog.com/resources/magic-rules/#R8023
#[cold]
#[inline(never)]
pub(super) fn push_players<L: Layout>(
    s: &State<L>,
    defending: PlayerSet,
    list: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    for player in s.players_in_turn_order(defending) {
        list.push(Opt::AttackPlayer(player))?;
    }
    Ok(())
}

/// The defending players who have declared blockers or been passed over this combat: those
/// the open block declaration, or the payment for it, names, or nobody before it opens.
#[inline]
pub(super) fn done<L: Layout>(s: &State<L>) -> PlayerSet {
    if let Pending::DeclareBlockers { done, .. }
    | Pending::PayingToBlock { done, .. }
    | Pending::AgreeToBlock { done }
    | Pending::PayingPartsToBlock { done, .. }
    | Pending::ColorForLife(crate::state::ColorForLife::Blocking { done, .. }) = *s.pending()
    {
        done
    } else {
        PlayerSet::NOBODY
    }
}

/// The most that the open declaration of blockers may cost, as the mana value of its mana and as its
/// life: [`u8::MAX`] for no limit, and less than what the player declaring refused to pay
/// ([`Pending::DeclareBlockers`]).
#[inline]
pub(super) fn most<L: Layout>(s: &State<L>) -> u8 {
    if let Pending::DeclareBlockers { most, .. } = *s.pending() {
        most
    } else {
        u8::MAX
    }
}

/// The player who chooses how the creatures of the defending player `player` block: that player
/// ([CR 509.1a]: "The defending player chooses which creatures they control, if any, will
/// block."), or the one that an effect says chooses instead
/// ([`vellum_card::Governed::ChooseBlocks`], [`vellum_card::Governed::AttackerChoosesBlocks`]). Of
/// several such effects, the last to begin says who it is. One test in a game with no card that says
/// it.
///
/// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
#[inline]
pub(super) fn chooser<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Seat {
    said_to_choose(s, t, player, RuleKind::ChooseBlocks)
}

/// The player who chooses which creatures attack: the active player ([CR 508.1a]: "The active player
/// chooses which creatures that they control, if any, will attack."), or the one that an effect says
/// chooses instead ([`vellum_card::Governed::ChooseAttackers`]). Of several such effects, the last to
/// begin says who it is. What each creature attacks is still the active player's to choose
/// (see [CR 508.1b]). One test in a game with no card that says it.
///
/// [CR 508.1a]: https://yawgatog.com/resources/magic-rules/#R5081a
/// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
#[inline]
pub(super) fn attack_chooser<L: Layout>(s: &State<L>, t: &GameTable) -> Seat {
    attack_chooser_of(s, t, attacking_player(s))
}

/// [`attack_chooser`] of the creatures that the active player `player` controls.
#[inline]
pub(super) fn attack_chooser_of<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Seat {
    said_to_choose(s, t, player, RuleKind::ChooseAttackers)
}

/// The player that the last effect of `kind` on `player` to begin names, or `player` with none, and
/// once the one it names has left the game. A resolved effect began as it resolved, and a static
/// ability with its permanent's timestamp (see CR 613.7a).
#[inline]
fn said_to_choose<L: Layout>(s: &State<L>, t: &GameTable, player: Seat, kind: RuleKind) -> Seat {
    let of_kind = t.rules_of(kind);
    if of_kind.is_empty() {
        return player;
    }
    let named = |number: u32| {
        let seat = number.checked_sub(1)?;
        (Seat::ALL.into_iter()).find(|other| u32::from(other.get()) == seat)
    };
    let started = s.latest_rule_number(player, of_kind);
    let began = started.map(|(began, _)| began);
    let chooser = if attacker_chooses_since(s, t, kind) > began {
        Some(s.turn().active())
    } else {
        started.and_then(|(_, number)| named(number))
    };
    chooser
        .filter(|&chooser| s.players().contains(chooser))
        .unwrap_or(player)
}

/// The timestamp of the last permanent whose static ability says "The attacking player chooses how
/// each creature blocks each combat." ([`Governed::AttackerChoosesBlocks`]), a rule change of
/// `kind`. `None` while no permanent says it.
#[cold]
#[inline(never)]
fn attacker_chooses_since<L: Layout>(s: &State<L>, t: &GameTable, kind: RuleKind) -> Option<u16> {
    let says_it = |id| matches!(t.rule(id).what, Governed::AttackerChoosesBlocks);
    // A game with another card that names who chooses looks at no permanent.
    if !t.rules_of(kind).iter().any(says_it) {
        return None;
    }
    makers(s, t, kind)
        .filter(|&(_, id, _)| says_it(id))
        .map(|(maker, _, _)| s.object(maker).timestamp())
        .max()
}

/// The most that the attack being declared may cost `player`, as the mana value of what it costs and as how many
/// permanents pay the rest: [`u8::MAX`] for no limit, and less than what they refused to
/// pay ([`Pending::DeclareAttackers`]). What one player refused limits none of their teammates.
#[inline]
pub(super) fn attack_cost_most<L: Layout>(s: &State<L>, player: Seat) -> u8 {
    if let Pending::DeclareAttackers { most, .. } = *s.pending()
        && player == attacking_player(s)
    {
        most
    } else {
        u8::MAX
    }
}

/// The defending player declaring blockers now: the first in turn order from the active
/// player of those not yet done ([CR 802.4]): "each defending player in APNAP order declares
/// blockers as the declare blockers step begins. ... The first defending player declares all
/// their blocks, then the second defending player, and so on." In a game of two, the one
/// defending player.
///
/// [CR 802.4]: https://yawgatog.com/resources/magic-rules/#R8024
#[inline]
pub fn blocking_player<L: Layout>(s: &State<L>) -> Option<Seat> {
    declaring(s, done(s))
}

/// The defending player whose turn it is to declare once those of `done` have: [`blocking_player`]
/// while no question that says so is open.
#[inline]
pub(super) fn declaring<L: Layout>(s: &State<L>, done: PlayerSet) -> Option<Seat> {
    s.players_in_turn_order(s.defending_players())
        .find(|&player| !done.contains(player))
}

/// The first defending player not in `done`, in turn order, who has a creature that can block
/// now, with `done` grown by the players passed over for having none. A player who is not
/// being attacked has nothing to block, so only those attacked declare ([CR 802.4]): "If more
/// than one player is being attacked, controls a planeswalker that's being attacked, or
/// protects a battle that's being attacked, each defending player in APNAP order declares
/// blockers".
///
/// [CR 802.4]: https://yawgatog.com/resources/magic-rules/#R8024
#[inline]
pub(super) fn next_blocking_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    mut done: PlayerSet,
) -> Option<(Seat, PlayerSet)> {
    while let Some(player) = s
        .players_in_turn_order(s.defending_players())
        .find(|&player| !done.contains(player))
    {
        if super::can_declare_blockers_as(s, t, player) {
            return Some((player, done));
        }
        done.insert(player);
    }
    None
}

/// Once the defending player declaring blockers is done, opens the declaration of the next
/// defending player who can block, if any. Whether it opened one.
#[cold]
#[inline(never)]
pub(super) fn ask_next<L: Layout>(s: &mut State<L>, t: &GameTable, mut done: PlayerSet) -> bool {
    let Some(finished) = declaring(s, done) else {
        return false;
    };
    done.insert(finished);
    let Some((_, done)) = next_blocking_player(s, t, done) else {
        return false;
    };
    s.ask(Pending::DeclareBlockers {
        blocker: None,
        done,
        most: u8::MAX,
    });
    true
}

/// Whether the creature attacking `target` is attacking `player` or a planeswalker they
/// control, the only attackers `player`'s creatures can block ([CR 802.4a]): "A defending
/// player can block only with creatures they control. Those creatures can block only creatures
/// attacking that player, a planeswalker that player controls, or a battle that player
/// protects." Where teams share their turns, whoever of their team it attacks will do
/// ([`block_team::players`]). A layout of two seats has one defending player, who is always the one
/// attacked, so it never asks.
///
/// [CR 802.4a]: https://yawgatog.com/resources/magic-rules/#R8024a
#[cold]
#[inline(never)]
pub(super) fn attacks<L: Layout>(s: &State<L>, target: AttackTarget<L>, player: Seat) -> bool {
    match defender_of(s, target) {
        Some(attacked) => s.takes_turn_with(attacked, player),
        // An attacker of a battle that left has one defending player, or one defending team.
        None => {
            s.shares_turns()
                && matches!(target, AttackTarget::Removed)
                && s.defending_players()
                    .without_all(s.turn_team(player))
                    .is_empty()
        }
    }
}

/// The defending player for a creature attacking `target`, who may have stopped being attacked by it
/// as the target left combat ([`removed_defender`]).
pub(super) fn defender_of<L: Layout>(s: &State<L>, target: AttackTarget<L>) -> Option<Seat> {
    match target {
        AttackTarget::Player(attacked) => Some(attacked),
        AttackTarget::Planeswalker(walker) => Some(s.controller(walker)),
        AttackTarget::Battle(battle) => s.protector(battle),
        AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_) => removed_defender(s, target),
    }
}

/// The player who defends an attacker whose planeswalker or battle left combat, which "may be
/// blocked" (see [CR 506.4c]): the player who controlled the planeswalker, or the one defending
/// player. A battle that left in a game of more than two players leaves no one to name.
///
/// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
#[cold]
#[inline(never)]
pub(super) fn removed_defender<L: Layout>(s: &State<L>, target: AttackTarget<L>) -> Option<Seat> {
    match target {
        AttackTarget::RemovedPlaneswalker(player) => Some(player),
        AttackTarget::Removed => {
            let all = s.defending_players();
            (all.count() == 1).then(|| all.in_seat_order().next())?
        }
        AttackTarget::Player(_) | AttackTarget::Planeswalker(_) | AttackTarget::Battle(_) => None,
    }
}

/// Whether the attacker in `slot` counts when the blocks of `players` are checked, who are one player
/// or a team that blocks together ([CR 802.4b]): "When determining whether a defending player's blocks
/// are legal, ignore any creatures attacking other players and any blocking creatures controlled by
/// other players."
///
/// [CR 802.4b]: https://yawgatog.com/resources/magic-rules/#R8024b
#[inline]
pub(super) fn counts_against<L: Layout>(s: &State<L>, slot: L::Slot, players: PlayerSet) -> bool {
    s.defending_players().count() == 1
        || s.defending_player(slot)
            .is_some_and(|player| players.contains(player))
}
