//! The planeswalkers that can't be attacked, as "The Aetherspark can't be attacked" says, or that no
//! more creatures can, as "No more than one creature can attack The Eternal Wanderer each combat."
//! says once one does. "Creatures they control can't attack Jaces you control this turn." is said by a
//! resolved effect of a player's planeswalkers with one subtype.
//!
//! Such an ability restricts the declaration of attackers alone. A creature that an effect puts
//! onto the battlefield attacking may still attack the planeswalker (see [CR 508.4c]): "A creature
//! that's put onto the battlefield attacking or that is stated to be attacking isn't affected by
//! requirements or restrictions that apply to the declaration of attackers." So `arrival` reads
//! [`super::attack_targets`] instead.
//!
//! Implements: none. The parent module declares what a creature may attack (CR 508.1).
//!
//! [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c

use vellum_card::Governed;

use super::crowded;
use crate::continuous::rule_change;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, RuleKind, State};
use crate::table::GameTable;

/// What a creature declared as an attacker can attack: [`super::attack_targets`] less the
/// planeswalkers and players that can't be attacked by another creature. Four tests while no card of
/// the game says so.
pub(crate) fn declared_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let mut list = super::attack_targets(s)?;
    if !t.rules_of(RuleKind::CantBeAttacked).is_empty()
        || !t.rules_of(RuleKind::PlayerCantBeAttacked).is_empty()
        || limits_possible(t)
    {
        list.retain(
            |opt| !matches!(*opt, Opt::Defender(Some(slot)) if cant_be_attacked(s, t, slot)),
        );
        if crowded::possible(t) {
            keep_players_with_room(s, t, 1, &mut list);
        }
    }
    Ok(list)
}

/// Whether an ability of the planeswalker in `slot` says that it can't be attacked now, or that no
/// creature can attack it beyond those that do ([`room`]). One that has lost the ability can be, and
/// so can one whose ability's condition is false. Also whether an effect keeps the active player's
/// creatures from attacking it ([`kind_protected`]).
pub fn cant_be_attacked<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let of_kind = t.rules_of(RuleKind::CantBeAttacked);
    (!of_kind.is_empty() && rule_change::says_of_itself(s, t, slot, of_kind))
        || room(s, t, slot) == Some(0)
        || (!t.rules_of(RuleKind::PlayerCantBeAttacked).is_empty() && kind_protected(s, t, slot))
}

/// Whether a resolved effect says that the creatures of the active player, the one who declares
/// attackers, can't attack planeswalkers with a subtype of the one in `slot` that its controller
/// controls ([`Governed::CantAttackMatchingPlaneswalkers`]). The effect keeps the seat of the player
/// whose creatures it is about, one more than its number.
#[cold]
#[inline(never)]
fn kind_protected<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> bool {
    let attacker = u32::from(s.turn().active().get()) + 1;
    s.started_rules_each(
        s.controller(slot),
        t.rules_of(RuleKind::PlayerCantBeAttacked),
    )
    .any(|(id, seat)| {
        matches!(t.rule(id).what, Governed::CantAttackMatchingPlaneswalkers { subtype, .. }
            if seat == attacker && s.has_subtype(t, slot, subtype))
    })
}

/// Whether a card of the game limits how many creatures can attack a planeswalker or a player.
#[inline]
pub(super) fn limits_possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::AttackersLimited).is_empty() || crowded::possible(t)
}

/// Removes from `targets` each player with no room for `many` more attackers
/// ([`crowded::player_room`]).
#[cold]
#[inline(never)]
fn keep_players_with_room<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    many: u64,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    targets.retain(|opt| {
        let player = if let Opt::AttackPlayer(player) = *opt {
            Some(player)
        } else if *opt == Opt::Defender(None) {
            s.defending_players().sole()
        } else {
            None
        };
        player
            .and_then(|player| crowded::player_room(s, t, player))
            .is_none_or(|room| room >= many)
    });
}

/// How many more creatures can be declared attacking the planeswalker in `slot`, if an ability of
/// its own limits them ([`vellum_card::PermanentRule::AttackedByAtMost`]). A creature whose target
/// is still to be chosen attacks the defending player until then, so it is not counted.
#[inline]
pub(crate) fn room<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Option<u64> {
    let most = rule_change::attackers_allowed(s, t, slot)?;
    let attacking = super::attack_cost::attacking(s)
        .filter(|a| s.object(a).attack_target() == Some(AttackTarget::Planeswalker(slot)));
    Some(u64::from(most).saturating_sub(s.each_token(attacking).count()))
}

/// Removes from `targets` each planeswalker and player with no room for all the tokens of the stack
/// `attacker`, which attack one thing together.
#[cold]
#[inline(never)]
pub(super) fn keep_room<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) {
    let many = s.multiplicity(attacker);
    targets.retain(|opt| {
        !matches!(*opt, Opt::Defender(Some(slot))
            if room(s, t, slot).is_some_and(|room| room < many))
    });
    if crowded::possible(t) {
        keep_players_with_room(s, t, many, targets);
    }
}
