//! The neighbours of a cost that some creatures owe to attack, or to block some attackers.

use vellum_card::{Amount, CostPart, Governed, ManaCost};

use super::{Neighbours, costs, leak, targets};

/// The neighbours of "[blockers] can't block [attackers] unless you pay [cost]"
/// ([`Governed::BlockCostAgainst`]) and "[creature] can't attack unless its controller pays [cost]"
/// ([`Governed::AttackCostOn`]).
pub(super) fn neighbours(what: Governed) -> Neighbours<Governed> {
    use Governed as G;
    if let G::AttackCostOn(objects, cost) = what {
        let amounts = costs::unsigned(cost.generic).map(|generic| {
            let cost = ManaCost { generic, ..cost };
            (
                format!("attack cost {generic}"),
                G::AttackCostOn(objects, cost),
            )
        });
        // The same cost, of blocking too.
        let blocks = (
            "blocking costs too".to_owned(),
            G::CombatCostOn(objects, cost),
        );
        return amounts.chain([blocks]).collect();
    }
    let G::BlockCostAgainst {
        blockers,
        attackers,
        cost,
    } = what
    else {
        unreachable!("a cost of some creatures");
    };
    let paying = |cost| G::BlockCostAgainst {
        blockers,
        attackers,
        cost: leak(cost),
    };
    let generic = |n| CostPart::GenericFor(leak(Amount::Fixed(n)));
    // Another amount, and as much of the other kind of payment.
    let mut out: Neighbours<Governed> = match *cost {
        CostPart::Life(n) => (costs::unsigned(n).filter(|&n| n > 0))
            .map(|n| (format!("{n} life to block"), paying(CostPart::Life(n))))
            .chain([("mana to block".to_owned(), paying(generic(n)))])
            .collect(),
        CostPart::GenericFor(&Amount::Fixed(n)) => costs::unsigned(n)
            .map(|n| (format!("{n} mana to block"), paying(generic(n))))
            .chain([("life to block".to_owned(), paying(CostPart::Life(n.max(1))))])
            .collect(),
        _ => Vec::new(),
    };
    out.extend(
        targets::filters_in(*attackers, targets::Scope::Battlefield)
            .into_iter()
            .map(|(name, filter)| {
                let attackers = leak(filter);
                let changed = G::BlockCostAgainst {
                    blockers,
                    attackers,
                    cost,
                };
                (name, changed)
            }),
    );
    out
}
