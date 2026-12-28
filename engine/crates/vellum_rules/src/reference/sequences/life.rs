//! What the mana abilities of a player take besides mana, for the payment reference.
//!
//! Implements: none. Reads the costs of mana abilities independently of the engine's solver.

use crate::card::ManaCost;
use crate::card::{AbilityKind, CostAction, CostPart};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::Paying;
use crate::state::{CounterKind, RuleKind, State};
use crate::table::GameTable;

use super::super::UNITS;
use super::Activation;

/// The symbols, not generic, of the prices of `player`'s mana abilities.
pub(super) fn price_symbols<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> u64 {
    (s.battlefield().iter())
        .filter(|&&slot| s.controller(slot) == player)
        .flat_map(|&slot| s.abilities(t, slot))
        .filter(|(_, a)| a.kind() == AbilityKind::Mana && a.cost().does(CostAction::Tap))
        .map(|(_, a)| a.cost().mana.total(0) - u64::from(a.cost().mana.generic))
        .sum()
}

/// The life the parts of `cost` take.
pub(super) fn life_part(cost: &crate::card::Cost) -> u8 {
    (cost.parts().iter())
        .map(|part| if let CostPart::Life(n) = *part { n } else { 0 })
        .sum()
}

/// The life that the rules the permanent in `slot` says of its mana abilities add to each, read from
/// its static abilities.
pub(in crate::reference) fn life_added<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
) -> u8 {
    (s.abilities(t, slot))
        .filter_map(|(_, a)| a.rule())
        .map(|rule| {
            if let vellum_card::Governed::ManaAbilitiesCostLife { life, .. } = rule.what {
                life
            } else {
                0
            }
        })
        .sum()
}

/// The energy counters the parts of `cost` take.
pub(super) fn energy_part(cost: &crate::card::Cost) -> u8 {
    (cost.parts().iter())
        .map(|part| {
            if let CostPart::PayCounters(CounterKind::Energy, n) = *part {
                n
            } else {
                0
            }
        })
        .sum()
}

/// Whether `player` controls a permanent with a mana ability that does more than add mana, as
/// "This land deals 2 damage to you." does, or an ability on the battlefield has a tap for mana do
/// more ([`vellum_card::Ability::after_added_mana`]).
pub(super) fn deals_damage<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> bool {
    s.battlefield().iter().any(|&slot| {
        let yours = s.controller(slot) == player;
        s.abilities(t, slot).any(|(_, a)| {
            a.after_added_mana().is_some()
                || yours && a.kind() == AbilityKind::Mana && !a.after_mana().is_empty()
        })
    })
}

/// The life that an effect lets `player` pay for mana ([`vellum_card::Governed::PayLifeForMana`]),
/// each payment as an ability of a permanent of its own, as many as they have the life for. None
/// where a mana ability takes life that this search does not count, or where a payment may exile
/// cards instead of taking life. Mana with no source pays for nothing that asks for one.
pub(super) fn paid_for_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: Paying<L>,
) -> Option<Vec<Vec<Activation>>> {
    let mut paid = Vec::new();
    if t.rules_of(RuleKind::PayLifeForMana).is_empty() || paying.refuses_sources() {
        return Some(paid);
    }
    for (life, color) in crate::mana::life_offers(s, t, player) {
        if deals_damage(s, t, player) || !t.rules_of(RuleKind::PayLife).is_empty() {
            return None;
        }
        let have = crate::mana::life_for_mana(s, t, player, paying);
        let times = usize::try_from(have / u64::from(life)).ok()?;
        if times > UNITS {
            return None;
        }
        let mut activation = Activation::of(ManaCost::NONE, &[(1 << color.index(), 1, false)]);
        activation.life = life;
        paid.extend(std::iter::repeat_n(vec![activation], times));
    }
    Some(paid)
}
