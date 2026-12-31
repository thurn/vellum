//! Which kind of rule change each cost to attack or to block is (see [CR 508.1h], see [CR 509.1d]).
//!
//! [CR 508.1h]: https://yawgatog.com/resources/magic-rules/#R5081h
//! [CR 509.1d]: https://yawgatog.com/resources/magic-rules/#R5091d
//!
//! Implements: none. Classifies combat rule changes described by card definitions.

use vellum_card::{Filter, Governed, Objects, Players, RuleChange, Zone};

use super::super::{RuleKind, Unchecked};
use super::for_controller;

/// "Planeswalkers you control", the only planeswalkers that a cost to attack in life names.
const YOUR_PLANESWALKERS: Objects = Objects::All {
    zone: vellum_card::Zone::Battlefield,
    filter: Filter::All(&[
        Filter::Types(vellum_card::Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ]),
};

pub(super) fn of(rule: &RuleChange) -> Result<RuleKind, Unchecked> {
    #[allow(
        clippy::wildcard_enum_match_arm,
        reason = "the caller names every cost that comes here"
    )]
    match rule.what {
        Governed::AttackCost(_)
        | Governed::AttackCostBy(_)
        | Governed::AttackCostWithPlaneswalkers(_)
        | Governed::AttackCostWithPlaneswalkersBy(_)
        | Governed::AttackTaxPerCounter
        | Governed::WalkerAttackTax(_) => for_controller(rule, RuleKind::AttackCost),
        // The planeswalkers are found by their controller, whom creatures attack beside them.
        Governed::AttackLifeCost { defended, .. } => {
            if defended == YOUR_PLANESWALKERS {
                for_controller(rule, RuleKind::AttackCost)
            } else {
                Err(Unchecked::Filter)
            }
        }
        // Of the creature with the ability, whose controller pays with permanents a filter accepts
        // as attackers are declared.
        Governed::AttackCostAnywhereBy(_) if matches!(rule.players, Players::EachPlayer) => {
            Ok(RuleKind::AttackCost)
        }
        // Of the creature with the ability, or of the creatures a filter accepts, whoever controls
        // them. Each one's controller pays.
        Governed::AttackCostPart {
            creatures:
                Objects::All {
                    zone: Zone::Battlefield,
                    filter,
                },
            ..
        } if filter.needs_a_resolution() || filter.reads_source_power() => Err(Unchecked::Filter),
        Governed::AttackCostPart {
            creatures:
                Objects::This
                | Objects::All {
                    zone: Zone::Battlefield,
                    ..
                },
            cost,
        }
        | Governed::AttackOrBlockCostPart(cost) => match cost.paid_to_attack() {
            Some((_, chosen))
                if !chosen.filter.needs_a_resolution() && !chosen.filter.reads_source_power() =>
            {
                for_controller(rule, RuleKind::AttackCostPart)
            }
            Some(_) => Err(Unchecked::Filter),
            None => Err(Unchecked::Rule),
        },
        Governed::BlockCost(cost)
            if matches!(rule.players, Players::EachPlayer)
                && cost.x == 0
                && cost.hybrid.is_empty() =>
        {
            Ok(RuleKind::BlockCost)
        }
        // Of the creature with the ability, of the one that the permanent with it is attached to, or
        // of the creatures a filter accepts, whose controller pays.
        Governed::BlockCostAgainst {
            blockers:
                blockers @ (Objects::This
                | Objects::AttachedTo
                | Objects::All {
                    zone: Zone::Battlefield,
                    ..
                }),
            attackers,
            cost,
        } => {
            let unread = |filter: &vellum_card::Filter| {
                filter.needs_a_resolution() || filter.reads_source_power()
            };
            if unread(attackers)
                || matches!(blockers, Objects::All { filter, .. } if unread(&filter))
            {
                return Err(Unchecked::Filter);
            }
            let resolves = matches!(cost, vellum_card::CostPart::GenericFor(amount)
                if amount.needs_a_resolution());
            if !cost.paid_to_block() || resolves {
                return Err(Unchecked::Rule);
            }
            for_controller(rule, RuleKind::BlockCostAgainst)
        }
        // Said by a resolved effect alone, which keeps the amount it began with ([`super::super::number`]).
        Governed::BlockCostBy(_) if matches!(rule.players, Players::EachPlayer) => {
            Ok(RuleKind::BlockCost)
        }
        // Per-creature combat cost on the creature with the ability, or on an enchanted or equipped
        // creature, read at declaration.
        Governed::CombatCostOn(Objects::This | Objects::AttachedTo, cost)
        | Governed::AttackCostOn(Objects::This | Objects::AttachedTo, cost)
            if cost.x == 0 && cost.hybrid.is_empty() =>
        {
            for_controller(rule, RuleKind::CombatCostOn)
        }
        Governed::CombatCostOnBy(Objects::This | Objects::AttachedTo, amount)
            if !amount.needs_a_resolution() =>
        {
            for_controller(rule, RuleKind::CombatCostOn)
        }
        // A cost for some players only, or one that no code reads.
        _ => Err(Unchecked::Rule),
    }
}
