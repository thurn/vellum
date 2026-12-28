//! Requirements to attack one planeswalker or battle ([`vellum_card::Governed::AttacksPermanentIfAble`]):
//! "target creature attacks this planeswalker during its controller's next turn if able". Each is
//! one of a creature's requirements to attack ([CR 508.1d]): "If the number of requirements that
//! are being obeyed is fewer than the maximum possible number of requirements that could be obeyed
//! without disobeying any restrictions, the declaration of attackers is illegal." It is obeyed only
//! by attacking that very object, so once the permanent has left, or can't be attacked, the
//! creature may attack anything or nothing (see CR 400.7).
//!
//! Every function here is out of line and asked only in a game with a card that says it
//! ([`RuleKind::AttacksPermanent`]).
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use super::unattackable::{keep_room, limits_possible};
use super::{attack_cost, attackable};
use crate::PlayerSet;
use crate::actions::goad;
use crate::continuous::combat_rules::{attacks_for_free, combat_rules_on};
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::state::{AttackTarget, ObjectRef, RuleKind, State};
use crate::table::GameTable;

/// How many requirements of the creature in `slot` attacking the permanent in `attacked` obeys:
/// one for each effect that started one for the two of them.
#[cold]
#[inline(never)]
pub(crate) fn obeyed_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    defender: L::Slot,
) -> u32 {
    let (creature, defender) = (s.object_ref(slot), s.object_ref(defender));
    let rules = combat_rules_on(s, t, slot).common(t.rules_of(RuleKind::AttacksPermanent));
    let mut obeyed = of_its_controller(s, t, slot, defender);
    for id in rules.iter() {
        for partner in s.rule_partners(creature, id) {
            obeyed += u32::from(partner == defender);
        }
    }
    obeyed
}

/// The requirements of the controller of the creature in `slot`, made of each of their creatures
/// ([`vellum_card::Governed::PlayersCreaturesAttackPermanentIfAble`]), that attacking `defender`
/// obeys.
pub(crate) fn of_its_controller<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    defender: ObjectRef<L>,
) -> u32 {
    let rules = t.rules_of(RuleKind::AttacksPermanent);
    let mut obeyed = 0;
    if rules.is_empty() {
        return obeyed;
    }
    for (_, _, partner) in s.started_group_rules(s.controller(slot), rules) {
        obeyed += u32::from(partner == Some(defender));
    }
    obeyed
}

/// The most such requirements that the creature in `slot` can obey by attacking one permanent it
/// may attack for free (see [CR 508.1d]): "If a creature can't attack unless a player pays a cost,
/// that player is not required to pay that cost". None in a game with no card that says it.
///
/// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
#[cold]
#[inline(never)]
pub(crate) fn best<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> Result<u32, Full> {
    let rules = t.rules_of(RuleKind::AttacksPermanent);
    let controller = s.controller(slot);
    if combat_rules_on(s, t, slot).common(rules).is_empty()
        && s.started_rules_for(controller).common(rules).is_empty()
    {
        return Ok(0);
    }
    let mut targets = attackable::targets(s, t, slot)?;
    if limits_possible(t) {
        keep_room(s, t, slot, &mut targets);
    }
    let mut best = 0;
    for &opt in targets.as_slice() {
        let target = attack_cost::target_of(s, opt);
        if let AttackTarget::Planeswalker(defender) | AttackTarget::Battle(defender) = target
            && attacks_for_free(s, t, slot, target)?
        {
            best = best.max(obeyed_by(s, t, slot, defender));
        }
    }
    Ok(best)
}

/// Keeps of the targets offered to `attacker` those that obey the most of its requirements to
/// attack a player or a permanent, if any obeys one. `goaders` and `toward` count those to attack
/// a player ([`goad::of_a_player`]). A target that costs something to attack obeys none.
#[cold]
#[inline(never)]
pub(crate) fn keep_targets<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attacker: L::Slot,
    goaders: PlayerSet,
    toward: &dyn Fn(Seat) -> u32,
    targets: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    let mut best = 0;
    let mut kept: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for &opt in targets.as_slice() {
        let target = attack_cost::target_of(s, opt);
        let obeyed = match target {
            AttackTarget::Player(player) => {
                goad::of_a_player(s, t, attacker, goaders, player, &toward)?
            }
            AttackTarget::Planeswalker(defender) | AttackTarget::Battle(defender)
                if attacks_for_free(s, t, attacker, target)? =>
            {
                obeyed_by(s, t, attacker, defender)
            }
            AttackTarget::Planeswalker(_)
            | AttackTarget::Battle(_)
            | AttackTarget::Removed
            | AttackTarget::RemovedPlaneswalker(_) => 0,
        };
        if obeyed > best {
            best = obeyed;
            kept = Default::default();
        }
        if obeyed == best {
            kept.push(opt)?;
        }
    }
    if best > 0 {
        *targets = kept;
    }
    Ok(())
}
